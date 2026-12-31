//! What:
//!  Every regular file below one folder,
//!  in the code-unit order JavaScript's `toSorted` answers,
//!  without descending a symbolic link.
//! Why:
//!  The layout readers share one no-link walk;
//!  this thin wrapper reuses the existing placement walk and only fixes its
//!  Unicode sort order to match the TypeScript helper.
//!  Captured from `package/git-policy/cli/bin/source-tree-files.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { sourceTreeFiles } from './source-tree-files.ts';
//! ```

/// Import the existing no-link walk so this module adds no second scanner.
use crate::source_placement_reading_the_source_tree::source_tree_files as walk_source_tree_files;
/// Import the shared UTF-16 string comparison.
use monochromatic_javascript_text::javascript_order as compare_utf16;
/// Import the filesystem error returned by the walk.
use std::io;
/// Import path types for the root and results.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Every regular file below `root`,
///  sorted by UTF-16 code units.
/// Why:
///  JavaScript's `toSorted` orders astral and private-use names differently from Rust's UTF-8 byte order,
///  and fixtures pin both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sourceTreeFiles({ root });
/// ```
pub fn source_tree_files(root: &Path) -> Result<Vec<PathBuf>, io::Error> {
    // The walk's files, which the shared scanner already collects without links.
    let mut files: Vec<PathBuf> = walk_source_tree_files(root)?;
    files.sort_by(|left, right| {
        return compare_utf16(&left.to_string_lossy(), &right.to_string_lossy());
    });
    return Ok(files);
}
