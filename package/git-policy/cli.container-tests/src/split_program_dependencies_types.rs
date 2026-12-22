//! What:
//!  The typed records the program dependency lines reading returns.
//! Why:
//!  Round thirteen and its follow-up bindings read dependency lines,
//!  named files and taken crates through public records instead of JSON
//!  objects or anonymous tuples.
//!  Field names serialize the way the captured TypeScript records read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { DependencyLineOwed, DependencyLineToLose, DependencyLinesReading } from './the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts';
//! ```

/// Import serde traits for captured corpus comparison.
use serde::{
    Deserialize,
    Serialize,
};
/// Import the owned path type.
/// `PathBuf` owns each source path where `Path` is only the borrowed view,
/// because the returned records outlive the walk that found the files.
use std::path::PathBuf;

/// What:
///  One dependency line the program's manifest owes a lifted library.
/// Why:
///  A library whose crate a file of the program names must have a line in the
///  manifest,
///  and the reason names each file that writes the crate path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyLineOwed = {
///   readonly library: string;
///   readonly crate: string;
///   readonly files: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyLineOwed {
    /// The library whose crate a file of the program writes.
    pub library: String,
    /// The crate name the manifest would write the line under.
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The files that write the library's crate path,
    /// keyed by their paths under the crate's `src` folder.
    pub files: Vec<String>,
}

/// What:
///  One dependency line the program's manifest holds and must lose.
/// Why:
///  A line is lost when no file of the program names a lifted library's own
///  crate,
///  or when a lifted library took a crate no held program file writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyLineToLose = {
///   readonly crate: string;
///   readonly line: string;
///   readonly namedLibrary?: string;
///   readonly tookBy: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyLineToLose {
    /// The crate name the line is written under.
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The line's own text,
    /// with its leading indentation taken off.
    pub line: String,
    /// The lifted library whose own crate the line names,
    /// and absent when the line names a crate of another kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub named_library: Option<String>,
    /// The lifted libraries whose files write the crate's path,
    /// in the order the plan lifts them.
    pub took_by: Vec<String>,
}

/// What:
///  What the program's manifest owes,
///  what it must lose and the counts of both sides.
/// Why:
///  Round thirteen's sentence and its done decision read these fields
///  together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DependencyLinesReading = {
///   readonly programFiles: number;
///   readonly libraryFiles: number;
///   readonly owed: readonly DependencyLineOwed[];
///   readonly toLose: readonly DependencyLineToLose[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyLinesReading {
    /// How many files the placing gives the program.
    pub program_files: usize,
    /// How many files the lifted libraries' packages hold.
    pub library_files: usize,
    /// Every lifted library line the manifest owes.
    pub owed: Vec<DependencyLineOwed>,
    /// Every dependency line of the manifest that must go.
    pub to_lose: Vec<DependencyLineToLose>,
}

/// What:
///  One program file with its path under the crate's `src` folder and its
///  blanked code.
/// Why:
///  A manifest line is kept when one of these files writes the crate path,
///  and an owed line names each matching file by its path under `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramFile = { readonly file: string; readonly under: string; readonly code: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgramFile {
    /// Absolute path of the file.
    pub file: PathBuf,
    /// Path of the file under the crate's `src` folder.
    pub under: String,
    /// The file's text with comments and literals blanked.
    pub code: String,
}

/// What:
///  One file of one lifted library's package with its blanked code.
/// Why:
///  A taken crate is read from the libraries' files,
///  and each match is attributed to the library whose package holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LibraryFile = { readonly library: string; readonly file: string; readonly code: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryFile {
    /// The library whose package holds the file.
    pub library: String,
    /// Absolute path of the file.
    pub file: PathBuf,
    /// The file's text with comments and literals blanked.
    pub code: String,
}

/// What:
///  The program files and the lifted libraries' files one placing gives.
/// Why:
///  Both sides of the split come from one placement reading and one source
///  walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TwoSides = { readonly program: readonly ProgramFile[]; readonly libraries: readonly LibraryFile[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TwoSides {
    /// The files the placing gives the program.
    pub program: Vec<ProgramFile>,
    /// Every file the lifted packages hold,
    /// in lift and walk order.
    pub libraries: Vec<LibraryFile>,
}
