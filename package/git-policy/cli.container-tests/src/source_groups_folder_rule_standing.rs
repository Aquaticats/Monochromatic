//! What:
//!  What the tree holds at an allow-list line's paths,
//!  which folders are groups,
//!  and the link plan one owed line asks for.
//! Why:
//!  A link written by the tool is the link the linter reads as the one its finding wanted,
//!  and missing paths,
//!  links and folders answer the same sentences as the TypeScript.
//!  Captured from `native-folder-rule-tree.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { groupFoldersOf, isAncestorOf, isFolderOfTheTree, standingAt, linkOf, noGroupFolderNote, allowListOf } from './native-folder-rule-tree.ts';
//! ```

/// Import the allow-list refusal.
use crate::source_groups_folder_rule_line::FolderRuleListError;
/// Import the shared no-link source tree walk.
use crate::source_placement_reading_the_source_tree::source_tree_files;
/// Import Node-compatible dirname for source paths.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// What:
///  `basename` takes the last component of a path as Node's `path.posix.basename` does.
/// Why:
///  The link is named after the target folder's last segment and an index file by its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.basename(path);
/// ```
use monochromatic_fs_path::basename;
/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import paths for crate roots and relative paths.
use std::path::Path;
/// What:
///  `PathBuf` is an owned growable filesystem path.
///  Its sibling `Path` is borrowed and could not be stored in a record that outlives the call that built it.
/// Why:
///  the rule builds a folder path and keeps it beside the files it will compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = join(root, name);
/// ```
use std::path::PathBuf;

/// The folder of a source folder that holds its links.
pub const USES_FOLDER_NAME: &str = "uses";
/// The link text standing in when a link's target cannot be read.
const UNREADABLE_LINK_TEXT: &str = "a target that cannot be read";
/// The folder index name that makes a folder a possible group.
const GROUP_INDEX_NAME: &str = "mod.rs";
/// The extension that makes a file a source file.
const SOURCE_EXTENSION: &str = ".rs";
/// The source folder below a crate root.
const SOURCE_FOLDER_NAME: &str = "src";
/// The folder holding a crate's two allow lists.
const ALLOW_LIST_FOLDER_NAME: &str = "layout-allow-list";
/// The folder rule's allow-list file name.
const ALLOW_LIST_FILE_NAME: &str = "folder-rule.txt";

/// What stands at one path of the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Standing = { kind: 'absent' } | { kind: 'link'; text: string } | { kind: 'other' };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Standing {
    /// A path nothing holds.
    Absent,
    /// A symbolic link and the text it holds.
    Link {
        /// The text the link holds.
        text: String,
    },
    /// A file,
    /// a folder or anything else that is not a link.
    Other,
}

/// The link one owed line asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkPlan = { readonly entryPath: string; readonly linkTarget: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkPlan {
    /// The entry's path relative to the crate's root.
    pub entry_path: String,
    /// What the link's own text holds relative to the `uses` folder.
    pub link_target: String,
}

/// The relative path from one absolute path to another,
/// with forward slashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative(from, to)
/// ```
pub fn relative_path_between(
    from: &Path,
    to: &Path,
) -> String {
    let from_parts: Vec<String> = from
        .components()
        .map(|part| return part.as_os_str().to_string_lossy().into_owned())
        .collect();
    let to_parts: Vec<String> = to
        .components()
        .map(|part| return part.as_os_str().to_string_lossy().into_owned())
        .collect();
    let mut common: usize = 0;
    while common < from_parts.len()
        && common < to_parts.len()
        && from_parts[common] == to_parts[common]
    {
        common += 1;
    }
    let mut parts: Vec<String> = Vec::new();
    for _ in common..from_parts.len() {
        parts.push("..".to_string());
    }
    for part in to_parts.iter().skip(common) {
        parts.push(part.clone());
    }
    if parts.is_empty() {
        return String::new();
    }
    return parts.join("/");
}

/// Append one name when it is not present yet,
/// keeping first-seen order.
fn push_unique(
    names: &mut Vec<String>,
    name: String,
) {
    if !names.contains(&name) {
        names.push(name);
    }
}

/// Every group folder of one crate,
/// read from the tree alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await groupFoldersOf(crateRoot)
/// ```
pub fn group_folders_of(crate_root: &Path) -> Result<Vec<String>, FolderRuleListError> {
    let source_root: PathBuf = crate_root.join(SOURCE_FOLDER_NAME);
    let files: Vec<PathBuf> = match source_tree_files(&source_root) {
        Ok(found) => found,
        Err(error) => {
            return Err(FolderRuleListError::new(format!(
                "the folder {} cannot be read, so no group folder of this tree can be told: {error}",
                source_root.display()
            )));
        }
    };
    // Every folder holding a source file, and every folder with a `mod.rs`.
    let mut sources: Vec<String> = Vec::new();
    let mut indexes: Vec<String> = Vec::new();
    for file in files {
        let file_text: String = file.to_string_lossy().into_owned();
        if !file_text.ends_with(SOURCE_EXTENSION) {
            continue;
        }
        let path: String = match file.strip_prefix(crate_root) {
            Ok(relative) => relative.to_string_lossy().replace('\\', "/"),
            Err(_) => file_text,
        };
        let folder: String = dirname_of(&path);
        push_unique(&mut sources, folder.clone());
        if basename(path.as_str()) == GROUP_INDEX_NAME {
            push_unique(&mut indexes, folder);
        }
    }
    // Every folder with a `mod.rs` and a source folder directly inside it.
    let mut groups: Vec<String> = Vec::new();
    for index in indexes {
        let inside: bool = sources.iter().any(|folder| {
            return *folder != index && dirname_of(folder) == index;
        });
        if inside {
            push_unique(&mut groups, index);
        }
    }
    return Ok(groups);
}

/// Whether one folder is above another in the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAncestorOf({ ancestor: 'src', folder: 'src/native/a' })
/// ```
pub fn is_ancestor_of(
    ancestor: &str,
    folder: &str,
) -> bool {
    let prefix: String = format!("{ancestor}/");
    return folder.starts_with(&prefix);
}

/// Whether one path of the crate is a folder of its tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await isFolderOfTheTree({ crateRoot, path })
/// ```
pub fn is_folder_of_the_tree(
    crate_root: &Path,
    path: &str,
) -> Result<bool, FolderRuleListError> {
    return match std::fs::symlink_metadata(crate_root.join(path)) {
        Ok(found) => Ok(found.is_dir()),
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(false);
            }
            return Err(FolderRuleListError::new(format!(
                "the path {path} cannot be read: {error}"
            )));
        }
    };
}

/// What stands at one path,
/// read without following a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await standingAt(path)
/// ```
pub fn standing_at(path: &Path) -> Result<Standing, FolderRuleListError> {
    let found = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(Standing::Absent);
            }
            return Err(FolderRuleListError::new(format!(
                "the path {} cannot be read: {error}",
                path.display()
            )));
        }
    };
    if !found.file_type().is_symlink() {
        return Ok(Standing::Other);
    }
    return match std::fs::read_link(path) {
        Ok(target) => Ok(Standing::Link {
            text: target.to_string_lossy().into_owned(),
        }),
        Err(error) => Ok(Standing::Link {
            text: format!("{UNREADABLE_LINK_TEXT}: {error}"),
        }),
    };
}

/// The link one owed line asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// linkOf({ crateRoot, from: 'src/native/a', to: 'src/native/b' })
/// ```
pub fn link_of(
    crate_root: &Path,
    from: &str,
    to: &str,
) -> LinkPlan {
    let entry_path: String = format!("{from}/{USES_FOLDER_NAME}/{}", basename(to));
    let uses_folder: PathBuf = crate_root.join(from).join(USES_FOLDER_NAME);
    let target_folder: PathBuf = crate_root.join(to);
    let link_target: String = relative_path_between(&uses_folder, &target_folder);
    return LinkPlan {
        entry_path,
        link_target,
    };
}

/// The sentence printed when the tree holds no group folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noGroupFolderNote()
/// ```
pub fn no_group_folder_note() -> String {
    return format!(
        "no group folder in this tree, so no summary-missing line was read (a group is a folder holding a {GROUP_INDEX_NAME} and a source folder directly inside it)"
    );
}

/// The list a run reads when a caller names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allowListOf(crateRoot)
/// ```
pub fn allow_list_of(crate_root: &Path) -> PathBuf {
    return crate_root
        .join(ALLOW_LIST_FOLDER_NAME)
        .join(ALLOW_LIST_FILE_NAME);
}
