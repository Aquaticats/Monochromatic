//! What:
//!  The one source folder every `[lib]` and `[[bin]]` path shares under `src/`.
//! Why:
//!  A move places files under the source root the manifest itself names,
//!  and refuses paths outside `src/` or two source roots by name.
//!  Captured from `package/git-policy/cli/bin/native-source-layout.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { sourceFolder } from './native-source-layout.ts';
//! ```

/// Import the layout refusal type.
use crate::source_layout_error::SourceLayoutError;
/// Import Node's `dirname` and `relative`.
use crate::source_layout_node_paths::{
    dirname,
    relative_posix,
};

/// What:
///  The source root's path under `src/`,
///  or empty text when sources stand at `src/` itself.
/// Why:
///  The manifest's declared target paths decide where every moved file goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sourceFolder({ paths });
/// ```
pub fn source_folder(paths: &[String]) -> Result<String, SourceLayoutError> {
    if paths.is_empty() {
        return Err(SourceLayoutError::new(
            "the crate's Cargo.toml gives no `[lib]` or `[[bin]]` path, so no source root is read",
        ));
    }
    // The folder under `src/` each path stands in.
    let mut folders: Vec<String> = Vec::new();
    for path in paths {
        let folder: String = dirname(path);
        if folder != "src" && !folder.starts_with("src/") {
            return Err(SourceLayoutError::new(format!(
                "the crate's Cargo.toml names '{path}', which stands outside 'src/', so the move cannot read a source root"
            )));
        }
        folders.push(relative_posix("src", &folder));
    }
    // The first folder, which every other path must share.
    let first: String = match folders.first() {
        Some(found) => found.clone(),
        None => {
            return Err(SourceLayoutError::new(
                "the crate's Cargo.toml names no source folder that one move could read",
            ));
        }
    };
    if folders
        .iter()
        .any(|folder| return folder.as_str() != first.as_str())
    {
        // Each folder once, in first-seen order, for the refusal.
        let mut unique: Vec<String> = Vec::new();
        for folder in &folders {
            if !unique.iter().any(|one| return one == folder) {
                unique.push(folder.clone());
            }
        }
        return Err(SourceLayoutError::new(format!(
            "the crate's Cargo.toml names source roots in {} folders ({}), so one move has no single source root",
            folders.len(),
            unique.join(", "),
        )));
    }
    if first == "." {
        return Ok(String::new());
    }
    return Ok(first);
}
