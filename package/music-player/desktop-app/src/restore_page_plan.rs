//! The selected track's page plan for the restore walk.

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the record of one folder's content.
use super::folder_read::FolderListing;
/// Imports the folder listing tools.
use super::folder_walk::{
    RestWalk,
    collect_tree,
    report_folder_subtree,
    walk_subtree_batched,
};
/// Imports the question whether two paths show one folder.
use crate::looking_for_the_saved_drive::is_the_same_folder;
/// Imports the cache handle whose actor receives finished-folder reports.
use crate::peakcache::CacheHandle;

/// Returns the page letter of a root-level name.
/// ASCII letters share one upper-case page and all other names share `#`.
fn root_letter(name: &str) -> String {
    return match name.chars().next() {
        Some(first) if first.is_ascii_alphabetic() => first.to_ascii_uppercase().to_string(),
        _ => "#".to_string(),
    };
}

/// What page the selected track belongs to.
pub(super) enum PagePlan {
    /// No selected track or it lies outside the opened folder.
    None,
    /// A track under a top-level folder whose page is that whole subtree.
    Folder {
        /// The top-level folder path.
        top: PathBuf,
        /// Tracks under the top-level folder in walk order.
        tracks: Vec<PathBuf>,
    },
    /// A direct root-level file whose page is its letter bucket.
    Letter {
        /// Root-level tracks on the same letter page in walk order.
        tracks: Vec<PathBuf>,
    },
}

/// Plans the page of `selected` below `root`.
/// It reads the page folder when the page is a top-level subtree.
pub(super) fn plan_page(
    root: &Path,
    selected: &Path,
    root_listing: &FolderListing,
    cache: &CacheHandle,
    sink: &mut RestWalk,
) -> PagePlan {
    let relative: &Path = match selected.strip_prefix(root) {
        Ok(relative) => relative,
        Err(_) => return PagePlan::None,
    };
    // What:     `if ..lies_in_a_trash_folder(selected, root) { return PagePlan::None; }` leaves early with no page.
    // Why:      A saved track in a trash folder is no track any more; listing its folder first would put it, and its
    //           neighbours, back into the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (liesInATrashFolder(selected, root)) return none;
    // ```
    if crate::trash_folders::lies_in_a_trash_folder(selected, root) {
        return PagePlan::None;
    }
    let mut components = relative.components();
    let first: &std::ffi::OsStr = match components.next() {
        Some(std::path::Component::Normal(name)) => name,
        _ => return PagePlan::None,
    };
    if components.next().is_some() {
        let top: PathBuf = root.join(first);
        let mut tracks: Vec<PathBuf> = Vec::new();
        collect_tree(&top, &mut tracks, cache, root, sink);
        return PagePlan::Folder {
            top,
            tracks,
        };
    }
    let selected_label: String = root_letter(&first.to_string_lossy());
    let mut tracks: Vec<PathBuf> = Vec::new();
    for path in &root_listing.files {
        let name = match path.file_name() {
            Some(name) => name.to_string_lossy(),
            None => continue,
        };
        if root_letter(&name) == selected_label {
            tracks.push(path.clone());
        }
    }
    return PagePlan::Letter {
        tracks,
    };
}

/// Which listed folder is `top`.
///
/// Windows,
/// macOS and drives that ignore letter case open a folder under any upper and lower case,
/// so the saved song's folder may be listed under another one than it was asked for,
/// and must not be listed a second time.
/// A name alone does not decide:
/// the drive is asked whether both are one folder,
/// and only about folders whose names differ in nothing but their letter case.
///
/// `'listing` ties the answer to the list it was found in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedAs(top: string, subdirs: readonly string[]): string | undefined
/// ```
fn listed_as<'listing>(
    top: &Path,
    subdirs: &'listing [PathBuf],
) -> Option<&'listing Path> {
    for dir in subdirs {
        if dir.as_path() == top {
            return Some(dir);
        }
    }
    let asked_name: String = top.file_name()?.to_string_lossy().to_lowercase();
    for dir in subdirs {
        // `let .. else` leaves this turn of the loop when the path has no last name.
        let Some(name) = dir.file_name() else {
            continue;
        };
        if name.to_string_lossy().to_lowercase() == asked_name && is_the_same_folder(dir, top) {
            return Some(dir);
        }
    }
    return None;
}

/// Walks the root in final order.
/// The selected folder's page is spliced at its place in walk order.
pub(super) fn walk_root_batched(
    root_listing: &FolderListing,
    plan: &PagePlan,
    sink: &mut RestWalk,
) -> bool {
    if !sink.push_folder(&root_listing.files) {
        return false;
    }
    let mut spliced: bool = false;
    let page_folder: Option<&Path> = match plan {
        PagePlan::Folder {
            top,
            ..
        } => listed_as(top, &root_listing.subdirs),
        _ => None,
    };
    for dir in &root_listing.subdirs {
        // A test can hold the walk here, to see what is on the screen before it ends.
        #[cfg(test)]
        crate::folder_question::hung_drive::wait_for(dir);
        match plan {
            PagePlan::Folder {
                tracks,
                ..
            } if page_folder == Some(dir.as_path()) => {
                if !sink.push_folder(tracks) {
                    return false;
                }
                spliced = true;
            }
            _ => {
                if !walk_subtree_batched(dir, sink) {
                    return false;
                }
            }
        }
    }
    if let PagePlan::Folder {
        tracks,
        ..
    } = plan
        && !spliced
        && !sink.push_folder(tracks)
    {
        return false;
    }
    // What:     Report the opened folder's own time locks now that every subfolder is listed.
    // Why:      The design tries the unit root's locks only when the whole unit is listed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reportFolderSubtree(sink.cache, sink.root, sink.root);
    // ```
    let root: PathBuf = sink.root.clone();
    report_folder_subtree(&sink.cache, &root, &root);
    return true;
}

/// What:
///     `#[path]` names the file of the test module.
/// Why:
///     the tests stand beside the plan they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './restore_page_plan_tests';
/// ```
#[cfg(test)]
#[path = "restore_page_plan_tests.rs"]
mod tests;
