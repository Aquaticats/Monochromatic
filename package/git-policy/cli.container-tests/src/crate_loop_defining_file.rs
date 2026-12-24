//! What:
//!  The file that defines one item a path reached,
//!  following re-exports through a work stack and a once-asked set.
//! Why:
//!  A file that only re-exports an item is no definition,
//!  so the walk follows `pub use`,
//!  a glob included,
//!  through as many hops as stand,
//!  and a re-export cycle ends when its name has already been asked about.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-defining-file.ts
//! ```

/// Import the reached-path record and resolver.
use crate::crate_loop_path_resolution::{
    Reached,
    ResolutionContext,
    reached_by_path,
};
/// Import serde's serializer for the two result shapes.
use serde::ser::{
    Serialize,
    SerializeMap,
    Serializer,
};
/// Import ordered sets for the asked keys and unique file records.
use std::collections::BTreeSet;

/// Import the unfollowed reason type.
use crate::crate_loop_use_shapes::UnfollowedKind;

/// The defining files of one item,
/// or the reason the walk stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { files: readonly string[] } | { kind: UnfollowedKind };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefiningResult {
    /// The defining files that were found,
    /// in the order the walk reached them,
    /// each listed once.
    Files(
        /// The file paths,
        /// relative to the crate's source folder,
        /// that define the item.
        Vec<String>,
    ),
    /// The walk stopped without a defining file;
    /// the kind names the reason.
    Stopped(
        /// Why the walk could not follow further:
        /// a private alias,
        /// a re-export outside the crate,
        /// or no defining file at all.
        UnfollowedKind,
    ),
}

/// What:
///  `impl Serialize for DefiningResult` writes the result as a one-key JSON object:
///  `files` for a found list or `kind` for a stop.
/// Why:
///  the JSON reading names the two shapes as the captured TypeScript record did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { files: [...] } | { kind: 'no-defining-file' }
/// ```
impl Serialize for DefiningResult {
    /// What:
    ///  write either the `files` entry or the `kind` entry,
    ///  then close the object.
    /// Why:
    ///  the document's `definitions` value holds one of those two shapes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.files ? { files: this.files } : { kind: this.kind };
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut map = serializer.serialize_map(Some(1))?;
        match self {
            DefiningResult::Files(files) => map.serialize_entry("files", files)?,
            DefiningResult::Stopped(kind) => {
                map.serialize_entry("kind", kind.text())?;
            }
        }
        return map.end();
    }
}

/// What:
///  add `file` to `files` only when it is not already listed.
/// Why:
///  a module reached through two re-export paths is one defining file,
///  and the result list keeps first-seen order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!files.includes(file)) files.push(file);
/// ```
fn push_file(
    files: &mut Vec<String>,
    file: String,
) {
    if !files.contains(&file) {
        files.push(file);
    }
}

/// Follow re-exports from one reached item to its defining files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definingFilesOf({ reached, context });
/// ```
pub fn defining_files_of(
    reached: &Reached,
    context: &ResolutionContext<'_>,
) -> DefiningResult {
    match reached {
        Reached::Module {
            file,
            ..
        } => return DefiningResult::Files(vec![file.clone()]),
        Reached::NoModule => return DefiningResult::Stopped(UnfollowedKind::NoModuleOfCrate),
        Reached::Item {
            file,
            item,
        } => {
            return walk_defining_files(file, item, context);
        }
        Reached::Outside | Reached::Nothing => {
            return DefiningResult::Stopped(UnfollowedKind::NoDefiningFile);
        }
    }
}

/// What:
///  walk the re-export graph from one reached item and item name until it finds the defining files,
///  or until the work stack is empty;
///  answer the files found or the kind of stop.
/// Why:
///  a file that only re-exports an item is no definition,
///  and a re-export cycle ends once a `(file, item)` pair has been asked.
/// The walk ends with `PrivateUseAlias` when a private alias of the name was seen,
/// `ReexportOutside` when the name reached outside the crate,
/// and `NoDefiningFile` otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = [[file, item]]; const asked = new Set();
/// while (pending.length > 0) { const [f, i] = pending.pop(); ... }
/// ```
fn walk_defining_files(
    file: &str,
    item: &str,
    context: &ResolutionContext<'_>,
) -> DefiningResult {
    let mut files: Vec<String> = Vec::new();
    let mut pending: Vec<(String, String)> = vec![(file.to_string(), item.to_string())];
    let mut asked: BTreeSet<String> = BTreeSet::new();
    let mut outside_seen: bool = false;
    let mut aliased_seen: bool = false;
    while let Some((one_file, one_item)) = pending.pop() {
        let key: String = format!("{one_file}\u{0000}{one_item}");
        if asked.contains(&key) {
            continue;
        }
        let _ = asked.insert(key);
        let scan = match context.scans.get(&one_file) {
            Some(found) => found,
            None => continue,
        };
        if scan.definitions.iter().any(|name| return name == &one_item) {
            push_file(&mut files, one_file);
            continue;
        }
        for entry in &scan.named {
            if !entry.exported {
                if !entry.glob && (entry.local_name == one_item) {
                    aliased_seen = true;
                }
                continue;
            }
            if !entry.glob && (entry.local_name != one_item) {
                continue;
            }
            let reexported: Reached = reached_by_path(&entry.segments, &one_file, context);
            match reexported {
                Reached::Outside => outside_seen = true,
                Reached::Module {
                    file: re_file,
                    ..
                } => {
                    if entry.glob {
                        pending.push((re_file, one_item.clone()));
                        continue;
                    }
                    push_file(&mut files, re_file);
                }
                Reached::Item {
                    file: re_file,
                    item: re_item,
                } => {
                    if entry.glob {
                        continue;
                    }
                    pending.push((re_file, re_item));
                }
                Reached::NoModule | Reached::Nothing => {}
            }
        }
    }
    if !files.is_empty() {
        return DefiningResult::Files(files);
    }
    let root_file: &str = match context.tree.file_of_chain.get("") {
        Some(found) => found.as_str(),
        None => "",
    };
    let asked_at_root: bool = asked.contains(&format!("{root_file}\u{0000}{item}"));
    if asked_at_root && !outside_seen {
        let mut exporters: Vec<String> = Vec::new();
        for (scan_file, scan) in context.scans {
            if scan.root_macros.iter().any(|name| return name == item) {
                exporters.push(scan_file.clone());
            }
        }
        if exporters.len() == 1 {
            return DefiningResult::Files(exporters);
        }
    }
    if aliased_seen {
        return DefiningResult::Stopped(UnfollowedKind::PrivateUseAlias);
    }
    return DefiningResult::Stopped(if outside_seen {
        UnfollowedKind::ReexportOutside
    } else {
        UnfollowedKind::NoDefiningFile
    });
}
