//! What:
//!     The lookup inputs,
//!     the result shapes and the internal candidate order used by finding what a word means.
//! Why:
//!     The public input and result types live together in one file,
//!     so the resolver and its tests share them without a loop between files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type { ExistingKind, ExistingPath, LookupInput, ProgramFile, ProgramMatch, ProgramSource, RefusedProgram, ResolvedWord } from './word_lookup_types.ts';
//! ```

/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     `ProgramFile`,
///     `ProgramMatch` and `ExistingPath` hold their paths as `WindowsPath`,
///     so a typed word and a found file compare without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::windows_programs::windows_itself` is the word under which Windows names its core.
/// Why:
///     The candidate for it needs a place like every other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsItself } from './windows_programs.ts';
/// ```
use crate::windows_programs::windows_itself;
/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn the lookup inputs
///     and results (`LookupInput`,
///     `ResolvedWord`,
///     `ProgramMatch` and their parts) into JSON and back.
/// Why:
///     The console sends a `LookupInput` to the service program and reads its `ResolvedWord` back,
///     so both sides share these records as JSON data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `ProgramSource` says where a program file was found.
///     The variants follow the order sources count in:
///     refused programs,
///     running programs,
///     App Paths,
///     Start menu shortcuts.
///     Its sibling is a bare rank number,
///     which would not say where the file was found.
/// Why:
///     Several matches are ordered by where they were found,
///     and a file found in several sources keeps the best source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramSource = 'refused' | 'running' | 'app_path' | 'start_menu' | 'given_path';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgramSource {
    /// A program in the refusal log.
    Refused,
    /// A program running now.
    Running,
    /// A program that Windows' App Paths list names.
    AppPath,
    /// A program a Start menu shortcut points at.
    StartMenu,
    /// A file the person named by its exact path.
    GivenPath,
}

/// What:
///     `ProgramFile` is one program file a source lists,
///     with the product name the file has where one is known.
/// Why:
///     Running programs,
///     App Paths and Start menu shortcuts each list a full path,
///     and a product name may be the only name a person knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramFile = { path: WindowsPath; product_name?: string; signer?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProgramFile {
    /// The full Windows path of the program file.
    pub path: WindowsPath,
    /// The product name the file has,
    /// or `None` when no source gave one.
    pub product_name: Option<String>,
    /// The valid signing company the caller found for the file,
    /// or `None` when it is unsigned or no source gave one.
    pub signer: Option<String>,
}

/// What:
///     `RefusedProgram` is one program the refusal log lists,
///     with its path,
///     its product name where one is known,
///     and how many times Windows refused it.
/// Why:
///     Refusals are the first source for names and the only source of refusal counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedProgram = { path: WindowsPath; product_name?: string; signer?: string; refused_count: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RefusedProgram {
    /// The full Windows path of the refused program file.
    pub path: WindowsPath,
    /// The product name the file has,
    /// or `None` when no source gave one.
    pub product_name: Option<String>,
    /// The valid signing company the caller found for the file,
    /// or `None` when it is unsigned or no source gave one.
    pub signer: Option<String>,
    /// How many refusals this program has;
    /// `u32` holds a count without a sign,
    /// where `usize` would vary with the platform and `u8` would run out too soon.
    pub refused_count: u32,
}

/// What:
///     `ExistingKind` says whether a path the caller checked is a file or a folder.
///     Its sibling is a bool,
///     which would not say which side `true` names.
/// Why:
///     A typed path means exactly the file or folder the caller found there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExistingKind = 'file' | 'folder';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExistingKind {
    /// A file at the path.
    File,
    /// A folder at the path.
    Folder,
}

/// What:
///     `ExistingPath` is one path the caller found on the PC,
///     with whether it is a file or a folder.
/// Why:
///     This crate does not read the filesystem,
///     so whether a typed path exists and what it is comes from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExistingPath = { path: WindowsPath; kind: ExistingKind; signer?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExistingPath {
    /// The Windows path the caller checked.
    pub path: WindowsPath,
    /// Whether that path is a file or a folder.
    pub kind: ExistingKind,
    /// The valid signing company of the file at the path,
    /// or `None` when it is a folder,
    /// unsigned,
    /// or the caller did not check it.
    pub signer: Option<String>,
}

/// What:
///     `LookupInput` is everything the lookup may read:
///     the program sources,
///     the list last shown to the person,
///     and the paths the caller checked.
///     Its sibling is reading those lists from Windows,
///     which belongs to another piece.
/// Why:
///     Passing every input in keeps the lookup free of files,
///     clocks and Windows,
///     and lets tests use the names measured on the owner's PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LookupInput = {
///   refused: RefusedProgram[];
///   running: ProgramFile[];
///   app_paths: ProgramFile[];
///   start_menu: ProgramFile[];
///   last_shown: RefusedProgram[];
///   existing_paths: ExistingPath[];
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct LookupInput {
    /// Programs in the refusal log,
    /// the first source for names.
    pub refused: Vec<RefusedProgram>,
    /// Programs running now,
    /// the second source for names.
    pub running: Vec<ProgramFile>,
    /// Programs Windows' App Paths list names,
    /// the third source for names.
    pub app_paths: Vec<ProgramFile>,
    /// Programs Start menu shortcuts point at,
    /// the fourth source for names.
    pub start_menu: Vec<ProgramFile>,
    /// The numbered list of refused programs last shown to the person;
    /// a typed number picks a line from this list even when the sources changed since.
    pub last_shown: Vec<RefusedProgram>,
    /// Paths the caller checked for existence and kind.
    pub existing_paths: Vec<ExistingPath>,
}

/// What:
///     `ProgramMatch` is one program file the lookup found,
///     with where it was found,
///     how often it was refused,
///     and whether it runs many Windows services.
/// Why:
///     A choice list shows each match's path,
///     source and refusal count,
///     and screens warn before answering for a shared host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramMatch = {
///   path: WindowsPath;
///   product_name?: string;
///   signer?: string;
///   source: ProgramSource;
///   refused_count: number;
///   runs_many_services: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ProgramMatch {
    /// The full Windows path of the matched program file.
    pub path: WindowsPath,
    /// The product name the file has,
    /// or `None` when no source gave one.
    pub product_name: Option<String>,
    /// The valid signing company of the matched file,
    /// or `None` when it is unsigned or no source gave one.
    pub signer: Option<String>,
    /// Where the file was found;
    /// the best source when several sources list the same file.
    pub source: ProgramSource,
    /// How many times the refusal log refused this program,
    /// zero when it was found by another source.
    pub refused_count: u32,
    /// Whether this file is `svchost.exe`,
    /// which runs many Windows services,
    /// so allowing it allows all of them.
    pub runs_many_services: bool,
}

/// What:
///     `ResolvedWord` is every result the lookup can give:
///     one program,
///     a folder,
///     a list to choose from,
///     offers that only contain the word,
///     or one reason nothing was answered.
///     Its sibling is one program always,
///     which could not say that several matched or that nothing did.
/// Why:
///     The lookup never guesses between several programs,
///     and the screens need each distinct outcome as its own result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolvedWord =
///   | { kind: 'program'; match: ProgramMatch }
///   | { kind: 'folder'; path: WindowsPath }
///   | { kind: 'choices'; matches: ProgramMatch[] }
///   | { kind: 'suggestions'; matches: ProgramMatch[] }
///   | { kind: 'no_match' }
///   | { kind: 'number_not_in_list'; list_length: number }
///   | { kind: 'empty_word' }
///   | { kind: 'not_program'; path: WindowsPath }
///   | { kind: 'missing_path'; path: WindowsPath };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ResolvedWord {
    /// Exactly one program has the typed name,
    /// or the typed number or path named one file.
    Program {
        /// The one program file the word means.
        program: ProgramMatch,
    },
    /// The typed path exists and is a folder.
    Folder {
        /// The folder path the person typed.
        path: WindowsPath,
    },
    /// Several programs have the typed name;
    /// choose from this list,
    /// best first.
    Choices {
        /// Every matching program file,
        /// best first.
        choices: Vec<ProgramMatch>,
    },
    /// No program has the typed name;
    /// these contain the word in their file or product name as a choice only.
    Suggestions {
        /// Every program whose file or product name contains the word,
        /// best first.
        suggestions: Vec<ProgramMatch>,
    },
    /// Nothing has the typed name and nothing contains it.
    NoMatch,
    /// The typed number is not a line of the last shown list.
    NumberNotInList {
        /// How many lines the last shown list had.
        list_length: usize,
    },
    /// The typed word was empty or only spaces or quotes.
    EmptyWord,
    /// The typed path exists as a file that is not a `.exe` program.
    NotProgram {
        /// The existing file path the person typed.
        path: WindowsPath,
    },
    /// The typed path does not exist.
    MissingPath {
        /// The missing path the person typed.
        path: WindowsPath,
    },
}

/// What:
///     `Candidate` is one deduplicated program source entry before it becomes a `ProgramMatch`.
///     Its sibling is `ProgramMatch`,
///     which also carries the derived shared-host flag.
/// Why:
///     Deduplication and best-first ordering work on the path,
///     product name,
///     source and refusal count only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Candidate = {
///   path: WindowsPath;
///   product_name?: string;
///   signer?: string;
///   source: ProgramSource;
///   refused_count: number;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Candidate {
    /// The full Windows path of the program file.
    pub(crate) path: WindowsPath,
    /// The product name the file has where one is known.
    pub(crate) product_name: Option<String>,
    /// The valid signing company of the file where one is known.
    pub(crate) signer: Option<String>,
    /// Where the file was found,
    /// the best source when several sources list it.
    pub(crate) source: ProgramSource,
    /// The total refusals counted for this file.
    pub(crate) refused_count: u32,
}

/// What:
///     `windows_itself_running` is the core of Windows as one more running program.
/// Why:
///     No list of programs names it,
///     and a person may type its name before anything of it was stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsItselfRunning(): Candidate
/// ```
pub(crate) fn windows_itself_running() -> Candidate {
    return Candidate {
        path: windows_itself(),
        product_name: None,
        signer: None,
        source: ProgramSource::Running,
        refused_count: 0,
    };
}

/// Best-first ordering of candidates:
/// earlier source first,
/// then more refusals first,
/// then path text.
impl Ord for Candidate {
    /// Compares two candidates in the order a choice list shows them.
    fn cmp(
        &self,
        other: &Candidate,
    ) -> std::cmp::Ordering {
        // An earlier source in the source order comes first.
        let source_order: std::cmp::Ordering = self.source.cmp(&other.source);
        if source_order != std::cmp::Ordering::Equal {
            return source_order;
        }
        // More refusals come before fewer refusals.
        let count_order: std::cmp::Ordering = other.refused_count.cmp(&self.refused_count);
        if count_order != std::cmp::Ordering::Equal {
            return count_order;
        }
        // Equal counts order by path text,
        // then the product name and signer break a final tie between equal paths.
        let path_order: std::cmp::Ordering = self.path.cmp(&other.path);
        if path_order != std::cmp::Ordering::Equal {
            return path_order;
        }
        let product_order: std::cmp::Ordering = self.product_name.cmp(&other.product_name);
        if product_order != std::cmp::Ordering::Equal {
            return product_order;
        }
        return self.signer.cmp(&other.signer);
    }
}

/// Marks `Candidate` as totally ordered so `sort()` can use the best-first comparator.
impl PartialOrd for Candidate {
    /// Hands partial ordering to the total comparator.
    fn partial_cmp(
        &self,
        other: &Candidate,
    ) -> Option<std::cmp::Ordering> {
        // `Some(...)` wraps the ordering because candidates always compare.
        return Some(self.cmp(other));
    }
}
