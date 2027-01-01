//! What:
//!     What a folder search gives back.
//! Why:
//!     The search and its single steps lie in two files and both speak of these types.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FoundFile = { foundPath: string; realPath: string };
//! export type FolderWalk = { files: FoundFile[]; unreadable: string[]; cancelled: boolean };
//! ```

/// What:
///     `std::path::PathBuf` is an owned path.
/// Why:
///     The results outlive the search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string; paths have no type of their own.
/// ```
use std::path::PathBuf;

/// What:
///     `FoundFile` is one file found by a folder search in both path forms.
///     `found_path` is where the search found it,
///     judged against folder rules;
///     `real_path` has links resolved,
///     which Windows Firewall needs in a rule.
/// Why:
///     Windows compares a rule with a program's real path,
///     so a rule naming a junction or symbolic link path does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoundFile = { foundPath: string; realPath: string };
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FoundFile {
    /// The path as found under the searched folder.
    pub found_path: PathBuf,
    /// The real path links resolved,
    /// used in a Windows firewall rule.
    pub real_path: PathBuf,
}

/// What:
///     `FolderWalk` is the files one search found and the subfolders it could not read.
/// Why:
///     An unreadable subfolder keeps the rules already known below it while the rest of the folder updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWalk = { files: FoundFile[]; unreadable: string[]; cancelled: boolean };
/// ```
pub struct FolderWalk {
    /// The matching files found,
    /// sorted by found path.
    pub files: Vec<FoundFile>,
    /// The subfolders that could not be read.
    pub unreadable: Vec<PathBuf>,
    /// Whether the caller's cancellation stopped the walk early.
    pub cancelled: bool,
}
