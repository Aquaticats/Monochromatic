//! What:
//!     Turns optional file or folder arguments into a filter over reported groups.
//! Why:
//!     A person working on one package wants only groups with a passage in that file or folder,
//!     and several paths may be given at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportPaths.ts
//! // buildPathSelector(root: string, args: string[]): PathSelector | undefined
//! ```

/// Import the shared records.
/// What:
///     `ReportGroup` and `ReportPassage` hold the grouped passages and their paths;
///     their siblings are the scoring and formatting records.
/// Why:
///     The path filter reads each candidate group's passage paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportGroup, ReportPassage } from './reportModel.ts';
/// ```
use crate::report_model::{
    ReportGroup,
    ReportPassage,
};
/// Import the folder lookup and path canonicalizer.
/// What:
///     `std::env::current_dir` reads the folder the command started in,
///     `std::fs::canonicalize` resolves a path to its real absolute form,
///     and `metadata` tells a file from a folder;
///     their siblings `read_dir` and `symlink_metadata` inspect contents or links instead.
/// Why:
///     A relative path argument is resolved from the caller's folder
///     and then matched against repository-relative passage paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realpathSync, statSync } from 'node:fs';
/// import { cwd } from 'node:process';
/// ```
use std::{
    env,
    fs,
};
/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a file system path and `PathBuf` owns one;
///     their siblings are `&str` and `String`.
/// Why:
///     Arguments may be relative or absolute and are canonicalized before matching.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     One selected path argument,
///     either one file or one folder.
/// Why:
///     A file matches exactly one passage path while a folder matches every passage under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SelectedPath = { kind: 'file'; relative: string } | { kind: 'folder'; relative: string };
/// ```
enum SelectedPath {
    /// One selected file.
    File {
        /// Repository-relative path of the selected file.
        relative: String,
    },
    /// One selected folder.
    Folder {
        /// Repository-relative path of the selected folder,
        /// empty when the whole checkout was named.
        relative: String,
    },
}

/// What:
///     The path filter built from the command's optional path arguments.
/// Why:
///     Empty arguments select every group,
///     while any arguments limit the report to groups with at least one matching passage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PathSelector { matchesGroup(group, passages): boolean }
/// ```
pub(crate) struct PathSelector {
    /// The selected file and folder entries.
    entries: Vec<SelectedPath>,
}

/// What:
///     Builds the optional path filter from command-line arguments relative to the caller's folder.
/// Why:
///     A missing path or a path outside the checkout must stop the report with a clear message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPathSelector(root: string, args: string[]): PathSelector | undefined
/// ```
pub(crate) fn build_path_selector(
    root: &Path,
    arguments: &[String],
) -> Result<Option<PathSelector>, String> {
    if arguments.is_empty() {
        return Ok(None);
    }
    // `canonicalize` gives the checkout root its real absolute path for comparing arguments.
    let canonical_root: PathBuf = fs::canonicalize(root).map_err(|error| {
        return format!(
            "{}: cannot resolve the checkout root: {error}; check that the checkout folder is readable, then run duplicate-prose report again",
            root.display()
        );
    })?;
    // `current_dir` resolves relative path arguments from the caller's folder.
    let current: PathBuf = env::current_dir().map_err(|error| {
        return format!(
            "cannot read the current folder: {error}; run duplicate-prose report from inside the checkout, then run it again"
        );
    })?;
    // `Vec::new()` collects one selector entry per argument.
    let mut entries: Vec<SelectedPath> = Vec::new();
    for argument in arguments {
        // `PathBuf::from` accepts both relative and absolute argument spellings.
        let given: PathBuf = PathBuf::from(argument);
        // `join` resolves a relative argument against the caller's folder and leaves absolute ones alone.
        let absolute: PathBuf = if given.is_absolute() {
            given
        } else {
            current.join(given)
        };
        // `metadata` follows a symbolic link to tell whether the target is a file or folder.
        let metadata = fs::metadata(absolute.as_path()).map_err(|error| {
            return format!(
                "{argument}: cannot read the selected path: {error}; pass a file or folder inside the checkout, then run duplicate-prose report again"
            );
        })?;
        // `canonicalize` removes .. and symbolic links before comparing with the checkout root.
        let canonical: PathBuf = fs::canonicalize(absolute.as_path()).map_err(|error| {
            return format!(
                "{argument}: cannot resolve the selected path: {error}; pass a file or folder inside the checkout, then run duplicate-prose report again"
            );
        })?;
        let relative: String = relative_checkout_path(canonical_root.as_path(), canonical.as_path())
            .map_err(|error| {
                return format!(
                    "{argument}: {error}; pass a file or folder inside the checkout, then run duplicate-prose report again"
                );
            })?;
        if metadata.is_dir() {
            entries.push(SelectedPath::Folder {
                relative,
            });
        } else {
            entries.push(SelectedPath::File {
                relative,
            });
        }
    }
    return Ok(Some(PathSelector {
        entries,
    }));
}

/// What:
///     Converts an absolute path under the checkout into its repository-relative slash spelling.
/// Why:
///     Passage paths use forward slashes relative to the checkout root,
///     so matching needs the same spelling on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativeCheckoutPath(root: string, path: string): string {
///   if (!path.startsWith(root + '/') && path !== root) throw new Error('is outside the checkout');
///   return path.slice(root.length + 1).replaceAll('\\\\', '/');
/// }
/// ```
fn relative_checkout_path(
    canonical_root: &Path,
    canonical_path: &Path,
) -> Result<String, String> {
    // `strip_prefix` refuses a path outside the checkout root.
    let relative: &Path = canonical_path
        .strip_prefix(canonical_root)
        .map_err(|_error| return "is outside the checkout".to_string())?;
    // `components` yields path pieces that are joined with forward slashes below.
    let mut parts: Vec<String> = Vec::new();
    for component in relative.components() {
        // `to_str` refuses a path component that is not UTF-8 text.
        let Some(text) = component.as_os_str().to_str() else {
            return Err("its path is not UTF-8 text".to_string());
        };
        parts.push(text.to_string());
    }
    return Ok(parts.join("/"));
}

/// What:
///     Says whether one group has a passage matching any selected path.
/// Why:
///     A selected file matches only its own path,
///     while a selected folder matches every passage path under that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchesGroup(selector: PathSelector, group: ReportGroup, passages: ReportPassage[]): boolean
/// ```
pub(crate) fn group_matches_selector(
    selector: &PathSelector,
    group: &ReportGroup,
    passages: &[ReportPassage],
) -> bool {
    for passage_index in group.passages.iter() {
        let path: &str = passages[*passage_index].path.as_str();
        for entry in selector.entries.iter() {
            let matches: bool = match entry {
                SelectedPath::File {
                    relative,
                } => path == relative.as_str(),
                SelectedPath::Folder {
                    relative,
                } => {
                    relative.is_empty()
                        || path.starts_with(format!("{relative}/").as_str())
                }
            };
            if matches {
                return true;
            }
        }
    }
    return false;
}
