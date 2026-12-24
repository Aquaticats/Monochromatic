//! What:
//!  Every use one release file writes,
//!  each path followed to its defining file,
//!  and every path the walk could not follow.
//! Why:
//!  A path's module segments name a module the tree holds,
//!  the first non-module segment names an item of that module's file,
//!  and a re-export carries the use further.
//!  A stop is kept with its reason so no path is silently dropped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-uses.ts
//! ```

/// Import the defining-file walk and its result.
use crate::crate_loop_defining_file::{
    DefiningResult,
    defining_files_of,
};
/// Import the one-file scan record.
use crate::crate_loop_file_scan::{
    NamedPath,
    OneFileScan,
    PathWritten,
};
/// Import the path resolver and its records.
use crate::crate_loop_path_resolution::{
    Reached,
    ResolutionContext,
    reached_by_path,
};
/// Import the use shapes.
use crate::crate_loop_use_shapes::{
    Unfollowed,
    UnfollowedKind,
    Use,
};
/// Import ordered maps for scan lookup.
use std::collections::BTreeMap;

/// The result of following one written path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { uses: Use[]; own: number; outside?: boolean; unfollowed?: Unfollowed };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsesOfPath {
    /// The uses one written path makes into files other than the writing one.
    pub uses: Vec<Use>,
    /// How many paths named only names of the writing file,
    /// so the use counts as one inside one file rather than a use of another file.
    pub own: usize,
    /// Whether the path names another crate,
    /// present as `true` only in that case and then left out of a zero case.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside: Option<bool>,
    /// The stop when the path could not be followed,
    /// absent when the path resolved to files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unfollowed: Option<Unfollowed>,
}

/// What one tree's sources use,
/// and the paths the walk could not follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UsesReading = {
///   uses: Use[];
///   unfollowed: Unfollowed[];
///   pathsWritten: number;
///   usesInsideOneFile: number;
///   pathsOfAnotherCrate: number;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UsesReading {
    /// Every use followed to its defining file.
    pub uses: Vec<Use>,
    /// Every path the walk could not follow,
    /// in source order.
    pub unfollowed: Vec<Unfollowed>,
    /// How many paths the release files wrote.
    pub paths_written: usize,
    /// How many paths named only names of the writing file.
    pub uses_inside_one_file: usize,
    /// How many paths named another crate.
    pub paths_of_another_crate: usize,
}

/// The uses one written path makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usesOfPath({ path, here, context });
/// ```
pub fn uses_of_path(
    path: &PathWritten,
    here: &str,
    context: &ResolutionContext<'_>,
) -> UsesOfPath {
    let reached: Reached = reached_by_path(&path.segments, here, context);
    match reached {
        Reached::Nothing => {
            return UsesOfPath {
                uses: Vec::new(),
                own: 0,
                outside: None,
                unfollowed: None,
            };
        }
        Reached::Outside => {
            return UsesOfPath {
                uses: Vec::new(),
                own: 0,
                outside: Some(true),
                unfollowed: None,
            };
        }
        Reached::NoModule => {
            return UsesOfPath {
                uses: Vec::new(),
                own: 0,
                outside: None,
                unfollowed: Some(Unfollowed {
                    from: here.to_string(),
                    written: path.written.clone(),
                    kind: UnfollowedKind::NoModuleOfCrate,
                }),
            };
        }
        _ => {}
    }
    let item: String = reached.item().to_string();
    let defined: DefiningResult = defining_files_of(&reached, context);
    match defined {
        DefiningResult::Stopped(kind) => {
            let own: bool = match context.scans.get(here) {
                Some(scan) => scan.definitions.iter().any(|name| return name == &item),
                None => false,
            };
            if own {
                return UsesOfPath {
                    uses: Vec::new(),
                    own: 1,
                    outside: None,
                    unfollowed: None,
                };
            }
            return UsesOfPath {
                uses: Vec::new(),
                own: 0,
                outside: None,
                unfollowed: Some(Unfollowed {
                    from: here.to_string(),
                    written: path.written.clone(),
                    kind,
                }),
            };
        }
        DefiningResult::Files(files) => {
            let mut uses: Vec<Use> = Vec::new();
            let mut own_count: usize = 0;
            for file in &files {
                if file == here {
                    own_count += 1;
                    continue;
                }
                uses.push(Use {
                    from: here.to_string(),
                    written: path.written.clone(),
                    item: item.clone(),
                    to: file.clone(),
                });
            }
            return UsesOfPath {
                uses,
                own: own_count,
                outside: None,
                unfollowed: None,
            };
        }
    }
}

/// What:
///  turn one named `use` entry into the path shape the resolver reads,
///  dropping its bound name and whether it was exported.
/// Why:
///  the resolver works from segments and the glob flag alone,
///  while the scan records the bound name and publication for the defining-file walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { written: entry.written, segments: entry.segments, glob: entry.glob };
/// ```
fn path_of_named(entry: &NamedPath) -> PathWritten {
    return PathWritten {
        written: entry.written.clone(),
        segments: entry.segments.clone(),
        glob: entry.glob,
    };
}

/// Follow every use of every release file of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usesOf({ files, scans, context });
/// ```
pub fn uses_of(
    files: &[String],
    scans: &BTreeMap<String, OneFileScan>,
    context: &ResolutionContext<'_>,
) -> UsesReading {
    let mut uses: Vec<Use> = Vec::new();
    let mut unfollowed: Vec<Unfollowed> = Vec::new();
    let mut paths_written: usize = 0;
    let mut uses_inside_one_file: usize = 0;
    let mut paths_of_another_crate: usize = 0;
    for file in files {
        let scan: &OneFileScan = match scans.get(file) {
            Some(found) => found,
            None => continue,
        };
        let mut paths: Vec<PathWritten> = scan.named.iter().map(path_of_named).collect();
        paths.extend(scan.paths.clone());
        for path in &paths {
            paths_written += 1;
            let one: UsesOfPath = uses_of_path(path, file, context);
            uses.extend(one.uses);
            uses_inside_one_file += one.own;
            if one.outside == Some(true) {
                paths_of_another_crate += 1;
            }
            if let Some(stop) = one.unfollowed {
                unfollowed.push(stop);
            }
        }
    }
    return UsesReading {
        uses,
        unfollowed,
        paths_written,
        uses_inside_one_file,
        paths_of_another_crate,
    };
}
