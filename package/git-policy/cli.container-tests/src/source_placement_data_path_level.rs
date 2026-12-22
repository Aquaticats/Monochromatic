//! What:
//!  The level the data's path keys carry above a file's own folder,
//!  and key spelling helpers.
//! Why:
//!  A decided row and a folder target keep the `native/` level a round wrote,
//!  while a file may stand one level up after a move removed that level.
//!  The level is read from the data itself and never typed here.
//!  Captured from `the-crate-split-rounds-left-level-a-data-path-carries.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { keyOfStandingPath, levelOfDataPaths, standingTwiceUnder } from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
//! ```

/// Import the placement data record whose keys carry the level.
use crate::source_placement::PlacementData;
/// Import a set for checking whether a path stands twice.
use std::collections::BTreeSet;

/// The empty level,
/// used when data keys no path or its paths disagree.
const NO_LEVEL: &str = "";

/// The separator paths under the source root are written with.
const SEPARATOR: &str = "/";

/// The first segment of a path written with forward slashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstSegmentOf({ path }: { path: string }): string { return path.split('/')[0] ?? ''; }
/// ```
fn first_segment_of(path: &str) -> String {
    return path.split(SEPARATOR).next().unwrap_or(NO_LEVEL).to_string();
}

/// The level every path key of the data carries,
/// read from the data's decided and folder keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function levelOfDataPaths({ data }: { data: PlacementData }): string
/// ```
pub fn level_of_data_paths(
    data: &PlacementData,
    decided_keys: &[String],
) -> String {
    // The segment each path key of the data begins with.
    let mut segments: BTreeSet<String> = BTreeSet::new();
    for path in decided_keys {
        segments.insert(first_segment_of(path));
    }
    for folder in data.folder_placement.keys() {
        segments.insert(first_segment_of(folder));
    }
    if segments.len() != 1 {
        return NO_LEVEL.to_string();
    }
    return segments
        .into_iter()
        .next()
        .unwrap_or_else(|| return NO_LEVEL.to_string());
}

/// The path a key of the data spells a standing file or folder with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyOfStandingPath({ pathUnderSource, level }: { pathUnderSource: string; level: string }): string
/// ```
pub fn key_of_standing_path(
    path_under_source: &str,
    level: &str,
) -> String {
    let prefix: String = format!("{level}{SEPARATOR}");
    if level == NO_LEVEL || path_under_source.starts_with(&prefix) {
        return path_under_source.to_string();
    }
    return format!("{level}{SEPARATOR}{path_under_source}");
}

/// The level-bearing path naming the same file when the tree also holds that level path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standingTwiceUnder({ pathUnderSource, level, paths }: { pathUnderSource: string; level: string; paths: Set<string> }): { underTheLevel?: string }
/// ```
pub fn standing_twice_under(
    path_under_source: &str,
    level: &str,
    paths: &BTreeSet<String>,
) -> Option<String> {
    let prefix: String = format!("{level}{SEPARATOR}");
    if level == NO_LEVEL || path_under_source.starts_with(&prefix) {
        return None;
    }
    // The level-bearing path of the same file.
    let under_the_level: String = format!("{level}{SEPARATOR}{path_under_source}");
    if paths.contains(&under_the_level) {
        return Some(under_the_level);
    }
    return None;
}
