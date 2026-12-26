//! What:
//!     Counting the programs that appeared today in a folder with a decision.
//! Why:
//!     A decision about a folder also holds for programs that come later.
//!     `wfwc rules` says "1 new today" beside such a folder,
//!     so nobody has to compare two lists to see that the decision still does its work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function noteNewPrograms(folder: WindowsPath, files: PresentFile[]): void
//! export function newTodayIn(folder: WindowsPath): number
//! ```

/// What:
///     `crate::core::ServiceCore` is the state of the service,
///     with the programs it knows and those that are new today.
/// Why:
///     Both functions here are methods of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::folders::check_time_for` tells when a folder was last looked through,
///     or `None` when it never was.
/// Why:
///     The first look at a folder finds programs that have been there for years.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkTimeFor } from './folders.ts';
/// ```
use crate::folders::check_time_for;
/// What:
///     `wfwc_rule_core::{ PresentFile, WindowsPath }` are a program found on the disk
///     and a path compared without regard to the size of letters.
/// Why:
///     A program that was only renamed from `Tool.exe` to `tool.exe` is not a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    WindowsPath,
};

/// Remembering and counting what is new today.
impl ServiceCore {
    /// What:
    ///     `note_new_programs` remembers the programs in `files` that were not known before.
    ///     It is called with what a repeated look at `folder` found,
    ///     before the known programs are replaced.
    /// Why:
    ///     Afterwards nothing tells old programs from new ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteNewPrograms(folder: WindowsPath, files: PresentFile[]): void
    /// ```
    pub fn note_new_programs(
        &mut self,
        folder: &WindowsPath,
        files: &[PresentFile],
    ) {
        if check_time_for(self.data.last_folder_checks.as_slice(), folder).is_none() {
            return;
        }
        for file in files {
            // `any` stops at the first program for which the closure says yes.
            let known: bool = self
                .data
                .present
                .iter()
                .any(|before| return before.path == file.path);
            if !known && !self.data.new_programs_today.contains(&file.path) {
                self.data.new_programs_today.push(file.path.clone());
            }
        }
    }

    /// What:
    ///     `new_today_in` counts the programs in `folder` that appeared today and are still there.
    /// Why:
    ///     An installer puts programs down for a moment and removes them again,
    ///     and those would make the number larger than what the person finds in the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// newTodayIn(folder: WindowsPath): number
    /// ```
    pub fn new_today_in(
        &self,
        folder: &WindowsPath,
    ) -> u32 {
        // A set keeps each value once,
        // so a program that is found again through a link counts as one.
        let mut programs: std::collections::BTreeSet<&WindowsPath> =
            std::collections::BTreeSet::new();
        for file in &self.data.present {
            if file.path.is_in_folder(folder) && self.data.new_programs_today.contains(&file.path) {
                programs.insert(&file.real_path);
            }
        }
        return u32::try_from(programs.len()).unwrap_or(u32::MAX);
    }
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     What was found is given as a list,
///     so the tests need no folder and no Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `programs_new_today.test.ts` beside this file.
/// ```
#[cfg(test)]
#[path = "programs_new_today_tests.rs"]
mod tests;
