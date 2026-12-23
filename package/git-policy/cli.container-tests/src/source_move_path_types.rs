//! What:
//!  The narrow records the source-move path rewrites read and return.
//! Why:
//!  The rewrite group hands typed boundary records to its siblings without restating the mover's top-level report,
//!  and field names follow the TypeScript wire spellings.
//!  Captured from `native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { PathRewrite, CarriedFolder, MovedPath, RewrittenFile } from './native-source-folder-move-types.ts';
//! ```

/// Import serialization for fixture-checked records.
use serde::{
    Deserialize,
    Serialize,
};
/// Import formatting for the move refusal sentence.
use std::fmt;

/// The suffixes of the files a move reads,
/// which end the path a run of quoted segments writes.
pub const THE_FILE_SUFFIXES_A_MOVE_READS: [&str; 5] = [".json", ".md", ".rs", ".toml", ".txt"];

/// The stem of the mover's own TypeScript files under `bin`,
/// which a move rewrites no path in.
pub const THIS_TOOLS_OWN_FILE_STEM: &str = "native-source-folder-move";

/// The file-keyed mover's own unit test file under `bin`,
/// left unrewritten by a move.
pub const THE_FILE_KEYED_MOVERS_TEST_FILE: &str = "native-source-file-move.unit.test.ts";

/// One moved path,
/// each end relative to the crate's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MovedPath = { from: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MovedPath {
    /// The path the file stood at.
    pub from: String,
    /// The path the file stands at now.
    pub to: String,
}

/// One file whose text a move rewrote,
/// with the one-based lines it changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RewrittenFile = { path: string; lines: readonly number[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RewrittenFile {
    /// The path under the crate's root after the move.
    pub path: String,
    /// The one-based numbers of the changed lines.
    pub lines: Vec<usize>,
}

/// One textual rewrite of a path that names a moved file or folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathRewrite = { from: string; to: string; aWholePath?: boolean; aListOfEveryTargetFolder?: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathRewrite {
    /// The old path as a line writes it.
    pub from: String,
    /// The new path it stands for.
    pub to: String,
    /// Whether the old path stands only where the path ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a_whole_path: Option<bool>,
    /// Whether the new path lists every target folder for a reader's page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a_list_of_every_target_folder: Option<bool>,
}

/// One folder a move carries away,
/// with the paths its files' folders stand at after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedFolder = { from: string; pathUnderSrc: string; to: readonly string[]; under: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarriedFolder {
    /// The folder's own name before the move.
    pub from: String,
    /// The folder's own path under `src/` before the move.
    pub path_under_src: String,
    /// Every path its files' folders stand at after the move.
    pub to: Vec<String>,
    /// Every old path the move rewrites that stands under this folder.
    pub under: Vec<String>,
}

/// One item a move widens,
/// with the user that reaches it from another target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Widened = { file: string; line: number; item: string; usedBy: string; folder: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Widened {
    /// The declaring file's path under the crate's root before the move.
    pub file: String,
    /// The one-based line the declaration stands on.
    pub line: usize,
    /// The item's name.
    pub item: String,
    /// The user's path under the crate's root.
    pub used_by: String,
    /// The folder the user stands in after the move.
    pub folder: String,
}

/// One field a move widens,
/// with the type whose visibility it takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WidenedField = { file: string; line: number; type: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidenedField {
    /// The declaring file's path under the crate's root before the move.
    pub file: String,
    /// The one-based line the field stands on.
    pub line: usize,
    /// The type the field belongs to.
    #[serde(rename = "type")]
    pub field_type: String,
}

/// The refusal a move raises when a file names one carried folder two ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceFolderMoveRefusalError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceMovePathRefusal {
    /// The sentence naming the file and what is wrong.
    pub message: String,
}

/// What:
///  `impl SourceMovePathRefusal` answers the error class name captured refusal records carry.
/// Why:
///  fixtures compare the name as well as the sentence,
///  so the name stands in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceFolderMoveRefusalError extends Error {}
/// ```
impl SourceMovePathRefusal {
    /// The error name the captured refusal records carry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'SourceFolderMoveRefusalError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "SourceFolderMoveRefusalError";
    }
}

// Show the refusal with the exact sentence the TypeScript throws.
/// What:
///  `impl fmt::Display for SourceMovePathRefusal` prints the refusal as its stored sentence alone.
/// Why:
///  the printed text matches the sentence the TypeScript throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for SourceMovePathRefusal {
    /// What:
    ///  `fmt` writes the refusal sentence into the formatter unchanged.
    /// Why:
    ///  callers print the refusal with `{}` and expect its own words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}

// Mark the refusal as a standard error.
/// What:
///  `impl std::error::Error for SourceMovePathRefusal` makes the refusal a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the rewrite steps' `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SourceFolderMoveRefusalError extends Error {}
/// ```
impl std::error::Error for SourceMovePathRefusal {}

/// The error of the filesystem-backed rewrite steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NewTextError = Error | SourceFolderMoveRefusalError;
/// ```
#[derive(Debug)]
pub enum SourceMovePathError {
    /// The move refused a file that writes one folder two ways.
    Refusal(
        /// The refusal carrying the sentence that names the file and what is wrong,
        /// kept typed so its class name reaches the caller.
        SourceMovePathRefusal,
    ),
    /// The filesystem or decoding failed.
    Io(
        /// The operating system's own error from the failed read or decode,
        /// passed on so its kind and message reach the caller.
        std::io::Error,
    ),
}

/// What:
///  `impl SourceMovePathError` answers the error class name captured outcome records carry.
/// Why:
///  a refusal reports its own class name while an operating-system failure reports plain `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name;
/// ```
impl SourceMovePathError {
    /// The error name the captured outcome records carry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            SourceMovePathError::Refusal(refusal) => refusal.name(),
            SourceMovePathError::Io(_) => "Error",
        };
    }
}

// Show an io error or a refusal with its exact sentence.
/// What:
///  `impl fmt::Display for SourceMovePathError` prints either a refusal or an operating-system error as its own sentence.
/// Why:
///  the printed text matches the sentence each case carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for SourceMovePathError {
    /// What:
    ///  `fmt` writes the refusal sentence or the operating-system error text into the formatter.
    /// Why:
    ///  callers print the error with `{}` and expect the sentence of whichever case it holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            SourceMovePathError::Refusal(refusal) => write!(formatter, "{refusal}"),
            SourceMovePathError::Io(error) => write!(formatter, "{error}"),
        };
    }
}

// Mark the error as a standard error.
/// What:
///  `impl std::error::Error for SourceMovePathError` makes the rewrite error a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed enum.
/// Why:
///  the rewrite steps' `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NewTextError extends Error {}
/// ```
impl std::error::Error for SourceMovePathError {}

// Turn a filesystem error into the move error without losing its text.
/// What:
///  `From<std::io::Error> for SourceMovePathError` wraps an operating-system error in the `Io` case.
/// Why:
///  the `?` operator in the rewrite steps then passes a failed read on without a manual match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (error) => error;
/// ```
impl From<std::io::Error> for SourceMovePathError {
    /// What:
    ///  `from` wraps the operating-system error in the `Io` case unchanged.
    /// Why:
    ///  its message and kind reach the caller as the kernel gave them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return error;
    /// ```
    fn from(error: std::io::Error) -> Self {
        return SourceMovePathError::Io(error);
    }
}

// Turn a refusal into the move error.
/// What:
///  `From<SourceMovePathRefusal> for SourceMovePathError` wraps a refusal in the `Refusal` case.
/// Why:
///  the `?` operator in the rewrite steps then passes a two-way spelling refusal on typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (refusal) => refusal;
/// ```
impl From<SourceMovePathRefusal> for SourceMovePathError {
    /// What:
    ///  `from` wraps the refusal in the `Refusal` case unchanged.
    /// Why:
    ///  its class name and sentence reach the caller as the check composed them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return refusal;
    /// ```
    fn from(refusal: SourceMovePathRefusal) -> Self {
        return SourceMovePathError::Refusal(refusal);
    }
}
