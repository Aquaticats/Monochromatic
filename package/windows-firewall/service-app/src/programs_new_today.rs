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
/// Import the map type that remembers which new programs were seen today.
/// What:
///     `std::collections::HashMap` is the standard library's hash table,
///     and `HashSet` is its sibling holding only keys.
/// Why:
///     `new_programs_today` is a list,
/// and asking whether one path is in it checked every entry;
///     a set answers each question in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;
/// What:
///     `wfwc_rule_core::{ PresentFile, Target, WindowsPath }` are a program found on the disk,
///     the part of an answer that names its folder,
///     and a path compared without regard to the size of letters.
/// Why:
///     A program that was only renamed from `Tool.exe` to `tool.exe` is not a new one,
///     and counting programs per folder answer reads the folder target.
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
///     `FolderProgramCounts` holds the program and new-today counts for every stored answer,
///     in the same order as `ServiceData.rules`.
///     Its sibling is a map keyed by rule id,
///     which would need a lookup for each answer when the view is built.
/// Why:
///     One pass over the rules and known programs fills both counts for every answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderProgramCounts = { programCount: (number | null)[]; newToday: number[] };
/// ```
pub(crate) struct FolderProgramCounts {
    /// What:
    ///     `program_count` holds the answer's folder program count,
    ///     or `None` for a program or port answer that has no folder programs.
    /// Why:
    ///     `ReadAnswers` sends `Option<u32>` for each stored answer in rule order.
    pub(crate) program_count: Vec<Option<u32>>,
    /// What:
    ///     `new_today` holds how many of those programs appeared today,
    ///     or zero for an answer that has no folder.
    /// Why:
    ///     `ReadAnswers` sends one new-today count beside each answer.
    pub(crate) new_today: Vec<u32>,
}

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
        // What:     `HashSet<&WindowsPath>` collects the paths already known from `present`,
        //           borrowing each path text from the list instead of copying it.
        // Why:      One check per found file replaces a scan of the whole known list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const knownPaths = new Set(present.map((before) => before.path));
        // ```
        let known_paths: HashSet<&WindowsPath> = self
            .data
            .present
            .iter()
            .map(|before| return &before.path)
            .collect();
        // What:     A second set owns the paths already marked new today,
        //           and the loop below adds each new path to both this set and the list.
        // Why:      Asking the list whether a path was new today scanned it for every file,
        //           and owning the paths lets the loop push onto the list without borrowing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newPaths = new Set(newProgramsToday);
        // ```
        let mut new_paths: HashSet<WindowsPath> =
            self.data.new_programs_today.iter().cloned().collect();
        for file in files {
            if known_paths.contains(&file.path) {
                continue;
            }
            if new_paths.insert(file.path.clone()) {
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
        // What:     `HashSet<&WindowsPath>` holds the paths marked new today, borrowing them from the list.
        // Why:      Checking membership in the list itself scanned every new program for every found file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newPaths = new Set(newProgramsToday);
        // ```
        let new_paths: HashSet<&WindowsPath> = self.data.new_programs_today.iter().collect();
        // A set keeps each value once,
        // so a program that is found again through a link counts as one.
        let mut programs: std::collections::BTreeSet<&WindowsPath> =
            std::collections::BTreeSet::new();
        for file in &self.data.present {
            if file.path.is_in_folder(folder) && new_paths.contains(&file.path) {
                programs.insert(&file.real_path);
            }
        }
        return u32::try_from(programs.len()).unwrap_or(u32::MAX);
    }

    /// What:
    ///     `folder_program_counts` counts the programs and new-today programs of every folder answer
    ///     in one walk over the stored rules and known programs.
    /// Why:
    ///     Scanning every known program for every folder answer would grow with the product of the two lists,
    ///     and `wfwc rules` calls this for one reply.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// folderProgramCounts(): FolderProgramCounts
    /// ```
    pub(crate) fn folder_program_counts(&self) -> FolderProgramCounts {
        // What:     `BTreeMap<WindowsPath, Vec<usize>>` maps each folder path to the indices of its answers,
        //           so several answers about the same folder share one lookup.
        // Why:      One ancestor path of a found program then finds every answer about that folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answersByFolder = new Map<string, number[]>();
        // ```
        let mut answers_by_folder: std::collections::BTreeMap<WindowsPath, Vec<usize>> =
            std::collections::BTreeMap::new();
        // `for (index, rule) in self.data.rules.iter().enumerate()` visits each stored answer with its position.
        for (index, rule) in self.data.rules.iter().enumerate() {
            // `if let Target::Folder { path } = &rule.target` selects only folder answers.
            if let Target::Folder {
                path,
            } = &rule.target
            {
                // `entry(path.clone()).or_default().push(index)` records this answer's index under its folder.
                answers_by_folder
                    .entry(path.clone())
                    .or_default()
                    .push(index);
            }
        }
        // What:     Two lists of `BTreeSet<&WindowsPath>` hold each answer's distinct real program paths
        //           and the distinct new-today real paths.
        // Why:      A set keeps each value once,
        //           so a program found again through a link counts as one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programs = data.rules.map(() => new Set<WindowsPath>());
        // const newPrograms = data.rules.map(() => new Set<WindowsPath>());
        // ```
        let mut programs: Vec<std::collections::BTreeSet<&WindowsPath>> =
            (0..self.data.rules.len())
                .map(|_index| return std::collections::BTreeSet::new())
                .collect();
        let mut new_programs: Vec<std::collections::BTreeSet<&WindowsPath>> =
            (0..self.data.rules.len())
                .map(|_index| return std::collections::BTreeSet::new())
                .collect();
        // What:     `new_paths` holds every path marked new today as an owned `WindowsPath`.
        // Why:      Membership in the persisted list would scan every new path for each found program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newPaths = new Set(data.newProgramsToday);
        // ```
        let new_paths: std::collections::BTreeSet<WindowsPath> =
            self.data.new_programs_today.iter().cloned().collect();
        // `for file in &self.data.present` visits every known program once.
        for file in &self.data.present {
            // What:     `file.path.as_str().split(['\\', '/']).filter(...).collect()` lists the non-empty path parts.
            // Why:      Every folder of this program is one prefix of these parts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parts = file.path.asStr().split(/[\\/]/).filter((part) => part !== '');
            // ```
            let parts: Vec<&str> = file
                .path
                .as_str()
                .split(['\\', '/'])
                .filter(|part| return !part.is_empty())
                .collect();
            // `if parts.len() < 2 { continue; }` skips a path that has no folder above it.
            if parts.len() < 2 {
                continue;
            }
            // `let is_new = new_paths.contains(&file.path)` checks today's list once for this program.
            let is_new: bool = new_paths.contains(&file.path);
            // What:     `prefix` builds each folder path from the first parts, joined by backslashes.
            // Why:      Looking each folder prefix up in the map reaches only answers about it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let prefix = '';
            // ```
            let mut prefix: String = String::new();
            // What:     `for (position, part) in parts.iter().enumerate().take(parts.len() - 1)` visits each folder prefix,
            //           ending before the file name itself.
            // Why:      A folder must have at least one part and fewer parts than the program path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let position = 0; position < parts.length - 1; position += 1) { ... }
            // ```
            for (position, part) in parts.iter().enumerate().take(parts.len() - 1) {
                // `if position > 0 { prefix.push('\\'); }` separates later parts.
                if position > 0 {
                    prefix.push('\\');
                }
                // `prefix.push_str(part)` adds this part to the folder prefix.
                prefix.push_str(part);
                // `WindowsPath::new(prefix.as_str())` wraps the current prefix for the map lookup.
                let folder: WindowsPath = WindowsPath::new(prefix.as_str());
                // What:     `let Some(indices) = answers_by_folder.get(&folder) else { continue; }`
                //           finds the answers about this folder or skips a prefix with none.
                // Why:      Most prefixes are not decided folders.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const indices = answersByFolder.get(folder); if (indices === undefined) continue;
                // ```
                let Some(indices) = answers_by_folder.get(&folder) else {
                    continue;
                };
                // `for index in indices` records this program in every answer about that folder.
                for index in indices {
                    programs[*index].insert(&file.real_path);
                    if is_new {
                        new_programs[*index].insert(&file.real_path);
                    }
                }
            }
        }
        // What:     `program_count` and `new_today` collect the counts in rule order.
        // Why:      The answer list reads them by the same position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const programCount: (number | null)[] = []; const newToday: number[] = [];
        // ```
        let mut program_count: Vec<Option<u32>> = Vec::with_capacity(self.data.rules.len());
        let mut new_today: Vec<u32> = Vec::with_capacity(self.data.rules.len());
        // `for (index, rule) in self.data.rules.iter().enumerate()` turns each answer's set size into a count.
        for (index, rule) in self.data.rules.iter().enumerate() {
            // `match &rule.target` gives `Some(count)` for folders and `None` for other answers.
            match &rule.target {
                Target::Folder {
                    ..
                } => {
                    program_count.push(Some(
                        u32::try_from(programs[index].len()).unwrap_or(u32::MAX),
                    ));
                    new_today.push(u32::try_from(new_programs[index].len()).unwrap_or(u32::MAX));
                }
                Target::Program {
                    ..
                }
                | Target::Port {
                    ..
                } => {
                    program_count.push(None);
                    new_today.push(0);
                }
            }
        }
        // `FolderProgramCounts { ... }` wraps both lists as the result.
        return FolderProgramCounts {
            program_count,
            new_today,
        };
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
