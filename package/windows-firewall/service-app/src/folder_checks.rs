//! What:
//!     Which look at a watched folder comes next,
//!     and what its result changes.
//! Why:
//!     A folder in use changes all the time:
//!     programs write logs,
//!     browsers fill their caches.
//!     Searching the whole folder after each change kept a third of a processor core busy
//!     on a PC with 49 decided folders.
//!     So a notice of Windows leads to a look at the place it names and nowhere else,
//!     and the full checks behind it rest in proportion to the time they need.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FolderCheck = { root: WindowsPath; places: Set<WindowsPath> }
//! export type FolderFindings = { files: PresentFile[]; unreadable: WindowsPath[]; searched: boolean; took: number }
//! export function noticeMatters(path: string, addsSomething: boolean, isFolder: () => boolean): boolean
//! // and the methods of ServiceCore for notices, turns and results
//! ```

/// What:
///     `std::collections::HashSet` is a set without an order.
/// Why:
///     Windows names the same place many times while a file is written,
///     and one look is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::HashSet;

/// What:
///     `crate::core::ServiceCore` is the state of the service.
/// Why:
///     Notices wait there and results go there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::{ FULL_FOLDER_CHECK_SECONDS, FolderCheckTime, REST_FOR_EACH_SECOND_OF_SEARCHING }`
///     are the shortest gap between two full checks of a folder,
///     when a folder was checked and how long that took,
///     and the rest that searching has to earn.
/// Why:
///     Together they say when a folder is due.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FULL_FOLDER_CHECK_SECONDS, FolderCheckTime, REST_FOR_EACH_SECOND_OF_SEARCHING } from './data.ts';
/// ```
use crate::data::{
    FULL_FOLDER_CHECK_SECONDS,
    FolderCheckTime,
    REST_FOR_EACH_SECOND_OF_SEARCHING,
};
/// What:
///     `crate::paths::all_watch_roots` lists the watched folders of all decisions.
/// Why:
///     A notice belongs to every watched folder around its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allWatchRoots } from './paths.ts';
/// ```
use crate::paths::all_watch_roots;
/// What:
///     `wfwc_rule_core::{ PresentFile, Target, WindowsPath }` are a program that is there,
///     what a decision is about and a path.
/// Why:
///     A look finds programs,
///     and what it means depends on the kind of decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Target,
    WindowsPath,
};

/// What:
///     `PROGRAM_ENDING` is how the name of a program ends.
/// Why:
///     Rules are about programs,
///     so other files need no look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRAM_ENDING = '.exe';
/// ```
const PROGRAM_ENDING: &str = ".exe";

/// What:
///     `FolderCheck` is one look at a watched folder.
/// Why:
///     After a notice only some places are looked at,
///     and a full check looks at everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderCheck = { root: WindowsPath; places: Set<WindowsPath> };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderCheck {
    /// The watched folder.
    pub root: WindowsPath,
    /// The files and folders in it to look at,
    /// or none to look at all of it.
    pub places: HashSet<WindowsPath>,
}

/// Asking a check how far it reaches.
impl FolderCheck {
    /// What:
    ///     `is_full` says whether the whole folder is looked at.
    /// Why:
    ///     Only then the time of the last full check moves on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isFull(): boolean { return this.places.size === 0; }
    /// ```
    pub fn is_full(&self) -> bool {
        return self.places.is_empty();
    }
}

/// What:
///     `FolderFindings` is what one look found.
/// Why:
///     The look runs beside the service,
///     and somebody can decide about the folder in the meantime.
///     So the result says what was asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderFindings = { files: PresentFile[]; unreadable: WindowsPath[]; searched: boolean; tookMilliseconds: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderFindings {
    /// The programs that are there.
    pub files: Vec<PresentFile>,
    /// Folders and files that could not be read,
    /// so that nobody knows about the programs in them.
    pub unreadable: Vec<WindowsPath>,
    /// Whether every program was looked for,
    /// as in a decided folder.
    /// Otherwise only the single programs somebody decided on were.
    pub searched: bool,
    /// How long it took.
    pub took_milliseconds: u64,
}

/// What:
///     `is_program` says whether a path names a program,
///     in any letter case.
/// Why:
///     Notices and refusals name all kinds of files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isProgram(path: string): boolean { return path.toLowerCase().endsWith('.exe'); }
/// ```
pub fn is_program(path: &str) -> bool {
    // `.get` gives `None` where the text is too short or would be cut inside a letter.
    let ending: Option<&str> = path
        .len()
        .checked_sub(PROGRAM_ENDING.len())
        .and_then(|start| return path.get(start..));
    return ending.is_some_and(|text| return text.eq_ignore_ascii_case(PROGRAM_ENDING));
}

/// What:
///     `notice_matters` says whether a change that Windows reports can add a program or take one away.
///     It can for a program itself,
///     and for a folder that appears,
///     which may have been moved here with programs in it.
///     A folder that is moved away keeps its rules until the next full check,
///     and rules for files that are not there do nothing.
///     `impl FnOnce() -> bool` is a function that is called at most once.
/// Why:
///     Nearly all changes are about other files.
///     Whether the place is a folder costs a question to Windows,
///     so it is asked only when it decides something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeMatters(path: string, addsSomething: boolean, isFolder: () => boolean): boolean
/// ```
pub fn notice_matters(
    path: &str,
    adds_something: bool,
    is_folder: impl FnOnce() -> bool,
) -> bool {
    return is_program(path) || (adds_something && is_folder());
}

/// What:
///     `rest_after` is how many seconds pass before the next full check
///     when searching took `milliseconds`.
/// Why:
///     Large folders do not keep the PC busy then,
///     and small ones are still checked every few minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restAfter(milliseconds: number): number
/// ```
fn rest_after(milliseconds: u64) -> i64 {
    let rest: u64 = milliseconds.saturating_mul(REST_FOR_EACH_SECOND_OF_SEARCHING) / 1000;
    return i64::try_from(rest)
        .unwrap_or(i64::MAX)
        .max(FULL_FOLDER_CHECK_SECONDS);
}

/// Notices,
/// turns and results of the looks at folders.
impl ServiceCore {
    /// What:
    ///     `note_folder_notice` queues a look at `place` for every watched folder around it.
    /// Why:
    ///     Windows drops notices when many arrive at once,
    ///     so a notice is only a hint to look.
    ///     With one decided folder inside another both have to hear of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteFolderNotice(place: WindowsPath): void
    /// ```
    pub fn note_folder_notice(
        &mut self,
        place: &WindowsPath,
    ) {
        for root in all_watch_roots(self.data.rules.as_slice()) {
            let is_the_root: bool = *place == root;
            if !is_the_root && !place.is_in_folder(&root) {
                continue;
            }
            // `iter_mut().find` lends the waiting check of this folder so that it can be changed.
            let waiting: Option<&mut FolderCheck> = self
                .notice_checks
                .iter_mut()
                .find(|check| return check.root == root);
            match waiting {
                Some(check) if is_the_root => check.places.clear(),
                // A full check that waits already looks here too.
                Some(check) if check.is_full() => {}
                Some(check) => {
                    check.places.insert(place.clone());
                }
                None => {
                    let mut places: HashSet<WindowsPath> = HashSet::new();
                    if !is_the_root {
                        places.insert(place.clone());
                    }
                    self.notice_checks.push(FolderCheck {
                        root,
                        places,
                    });
                }
            }
        }
    }

    /// What:
    ///     `note_refused_program` queues a look at a program that Windows stopped,
    ///     when it lies in a decided folder and the service does not know it yet.
    /// Why:
    ///     The refusal names the file.
    ///     So a program whose notice was lost gets its rule at its first try,
    ///     and not only at the next full check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteRefusedProgram(program: WindowsPath): void
    /// ```
    pub fn note_refused_program(
        &mut self,
        program: &WindowsPath,
    ) {
        let in_a_decided_folder: bool = self.data.rules.iter().any(|rule| {
            return matches!(&rule.target, Target::Folder { path } if program.is_in_folder(path));
        });
        if !in_a_decided_folder || !is_program(program.as_str()) {
            return;
        }
        let is_known: bool = self.data.present.iter().any(|file| {
            return file.path == *program || file.real_path == *program;
        });
        if !is_known {
            self.note_folder_notice(program);
        }
    }

    /// What:
    ///     `note_unseen_changes` remembers folders where something may have changed without a notice:
    ///     Windows had more changes than it could hand over,
    ///     or the folder was not watched for a while.
    /// Why:
    ///     Such a folder is checked in full earlier than the others.
    ///     Checking it at once would run again and again while an installer writes thousands of files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteUnseenChanges(folders: WindowsPath[]): void
    /// ```
    pub fn note_unseen_changes(
        &mut self,
        folders: &[WindowsPath],
    ) {
        for folder in folders {
            if !self.unseen_changes.contains(folder) {
                self.unseen_changes.push(folder.clone());
            }
        }
    }

    /// What:
    ///     `next_folder_to_check` takes the look whose turn it is now,
    ///     or `None`.
    ///     What a notice asked for comes before the full checks.
    /// Why:
    ///     One look runs at a time,
    ///     so searching never uses more than one core.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextFolderToCheck(now: number): FolderCheck | undefined
    /// ```
    pub fn next_folder_to_check(
        &mut self,
        now_unix_seconds: i64,
    ) -> Option<FolderCheck> {
        if !self.notice_checks.is_empty() {
            return Some(self.notice_checks.remove(0));
        }
        // `?` leaves with `None` when no folder is watched.
        let (root, due_at): (WindowsPath, i64) = self.next_full_check()?;
        // `then` runs the closure only for `true` and gives `None` otherwise.
        return (due_at <= now_unix_seconds).then(|| {
            return FolderCheck {
                root,
                places: HashSet::new(),
            };
        });
    }

    /// What:
    ///     `next_full_check` is the folder whose full check is due first,
    ///     with that moment in Unix seconds.
    ///     A folder that was never checked is due at zero.
    /// Why:
    ///     The service sleeps until then.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextFullCheck(): [WindowsPath, number] | undefined
    /// ```
    pub fn next_full_check(&self) -> Option<(WindowsPath, i64)> {
        let mut all_milliseconds: u64 = 0;
        for time in &self.data.last_folder_checks {
            all_milliseconds = all_milliseconds.saturating_add(time.took_milliseconds);
        }
        let mut first: Option<(WindowsPath, i64)> = None;
        for root in all_watch_roots(self.data.rules.as_slice()) {
            let last: Option<&FolderCheckTime> = self
                .data
                .last_folder_checks
                .iter()
                .find(|time| return time.folder == root);
            let due_at: i64 = match last {
                None => 0,
                // Only this folder comes early, so it rests for its own time and not for that of all.
                Some(time) if self.unseen_changes.contains(&root) => time
                    .checked_at_unix_seconds
                    .saturating_add(rest_after(time.took_milliseconds)),
                Some(time) => time
                    .checked_at_unix_seconds
                    .saturating_add(rest_after(all_milliseconds)),
            };
            let is_earlier: bool = first
                .as_ref()
                .is_none_or(|(_, earliest)| return due_at < *earliest);
            if is_earlier {
                first = Some((root, due_at));
            }
        }
        return first;
    }

    /// What:
    ///     `is_decided_folder` says whether somebody decided on this very folder.
    /// Why:
    ///     Such a folder is searched for programs.
    ///     One that is only watched for a single program in it is not.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isDecidedFolder(folder: WindowsPath): boolean
    /// ```
    pub fn is_decided_folder(
        &self,
        folder: &WindowsPath,
    ) -> bool {
        return self.data.rules.iter().any(|rule| {
            return matches!(&rule.target, Target::Folder { path } if path == folder);
        });
    }

    /// What:
    ///     `apply_folder_check` puts what a look found into the state.
    /// Why:
    ///     After a look at some places the rest of the folder stays as it was known,
    ///     and only a full check moves its time on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyFolderCheck(check: FolderCheck, findings: FolderFindings, now: number): void
    /// ```
    pub fn apply_folder_check(
        &mut self,
        check: &FolderCheck,
        findings: &FolderFindings,
        now_unix_seconds: i64,
    ) {
        let root: &WindowsPath = &check.root;
        if findings.searched != self.is_decided_folder(root) {
            // Somebody decided about this folder while the look ran, so it answers the wrong question.
            self.note_unseen_changes(std::slice::from_ref(root));
            return;
        }
        let files: &[PresentFile] = findings.files.as_slice();
        let unreadable: &[WindowsPath] = findings.unreadable.as_slice();
        if findings.searched {
            self.note_new_programs(root, files);
            if !check.is_full() {
                self.replace_present_at(&check.places, files, unreadable);
                if !unreadable.is_empty() {
                    // Perhaps an installer still holds a file, and no other notice comes for it.
                    self.note_unseen_changes(std::slice::from_ref(root));
                }
                return;
            }
            self.apply_folder_scan_parts(root, files, unreadable, now_unix_seconds);
        } else {
            self.apply_program_watch_scan_keeping(root, files, unreadable);
            self.record_folder_checked(root, now_unix_seconds);
        }
        self.unseen_changes.retain(|folder| return folder != root);
        // Windows reports no change behind a link that leads out of the folder,
        // so a folder with such a link never waits for the rest of the others.
        let leads_elsewhere: bool = files
            .iter()
            .any(|file| return !file.real_path.is_in_folder(root));
        if findings.searched && leads_elsewhere {
            self.note_unseen_changes(std::slice::from_ref(root));
        }
        for time in &mut self.data.last_folder_checks {
            if time.folder == *root {
                time.took_milliseconds = findings.took_milliseconds;
            }
        }
    }
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     When a folder is looked at,
///     and what a look changes,
///     is decided without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folder_checks.test.ts` beside this file.
/// ```
#[cfg(test)]
#[path = "folder_checks_tests.rs"]
mod tests;
