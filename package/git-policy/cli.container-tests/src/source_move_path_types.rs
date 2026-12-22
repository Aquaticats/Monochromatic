//! What:
//!  The narrow records the source-move path rewrites read and return.
//! Why:
//!  The rewrite group hands typed boundary records to its siblings without
//!  restating the mover's top-level report,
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
impl fmt::Display for SourceMovePathRefusal {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}

// Mark the refusal as a standard error.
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
    Refusal(SourceMovePathRefusal),
    /// The filesystem or decoding failed.
    Io(std::io::Error),
}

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
impl fmt::Display for SourceMovePathError {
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
impl std::error::Error for SourceMovePathError {}

// Turn a filesystem error into the move error without losing its text.
impl From<std::io::Error> for SourceMovePathError {
    fn from(error: std::io::Error) -> Self {
        return SourceMovePathError::Io(error);
    }
}

// Turn a refusal into the move error.
impl From<SourceMovePathRefusal> for SourceMovePathError {
    fn from(refusal: SourceMovePathRefusal) -> Self {
        return SourceMovePathError::Refusal(refusal);
    }
}
