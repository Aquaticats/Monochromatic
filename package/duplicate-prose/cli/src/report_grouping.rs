//! What:
//!     Joins scored pairs that share a passage into groups,
//!     hashes each group's paths and texts into its identifier,
//!     measures how far its files lie apart and orders the groups.
//! Why:
//!     A passage shared by two pairs makes one group,
//!     and far-apart copies should come first when two groups score nearly the same.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportGrouping.ts
//! // buildGroups(passages, pairs): ReportGroup[]
//! ```

/// Import the SHA-256 hasher that makes each group identifier.
/// What:
///     `Sha256` hashes bytes into a 32-byte digest and `Digest` gives it the `digest` and `update` methods;
///     its siblings `Sha1` and `Sha512` have different digest lengths.
/// Why:
///     A short prefix of the hash of the group's paths and texts stays the same when a passage moves
///     and changes when its path or text changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use sha2::{
    Digest,
    Sha256,
};
/// Import the map that gathers group members and their highest scores.
/// What:
///     `HashMap` keys values with no order;
///     its siblings `BTreeMap` keeps sorted order and `Vec` keeps duplicates.
/// Why:
///     Members and maximum scores are looked up by their union-find root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map<number, number[]>().
/// ```
use std::collections::HashMap;

/// Import the group identifier width and folder-distance bonus.
/// What:
///     `FOLDER_DISTANCE_BONUS` is the small score added per folder step,
///     and `GROUP_ID_HEX_DIGITS` is how many hexadecimal digits the identifier keeps;
///     their siblings are the report threshold and text length.
/// Why:
///     Ordering and identifiers read these named settings rather than literature literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_DISTANCE_BONUS, GROUP_ID_HEX_DIGITS } from './report_settings.ts';
/// ```
use crate::report_settings::{
    FOLDER_DISTANCE_BONUS,
    GROUP_ID_HEX_DIGITS,
};
/// Import the shared records.
/// What:
///     `ReportPassage` is the passage record,
///     `ScoredPair` is the edge record and `ReportGroup` is the group record;
///     their siblings are the scan result and current passages.
/// Why:
///     Grouping reads scored pairs and passages and returns the ordered report groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportGroup, ReportPassage, ScoredPair } from './reportModel.ts';
/// ```
use crate::report_model::{
    ReportGroup,
    ReportPassage,
    ScoredPair,
};

/// What:
///     Groups the scored pairs that share passages and orders the groups for the report.
/// Why:
///     Every connected component of pairs becomes one group,
///     and ordering uses the highest score with a small folder-distance bonus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildGroups(passages: ReportPassage[], pairs: ScoredPair[]): ReportGroup[]
/// ```
pub(crate) fn build_groups(
    passages: &[ReportPassage],
    pairs: &[ScoredPair],
) -> Vec<ReportGroup> {
    // `(0..passages.len()).collect()` gives each passage its own parent at first.
    let mut parent: Vec<usize> = (0..passages.len()).collect();
    for pair in pairs.iter() {
        union_roots(&mut parent, pair.first, pair.second);
    }
    // `HashMap::new()` collects each root's passage members and maximum edge score.
    let mut members_by_root: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut max_scores: HashMap<usize, f64> = HashMap::new();
    for pair in pairs.iter() {
        let first_root: usize = find_root(&mut parent, pair.first);
        let second_root: usize = find_root(&mut parent, pair.second);
        members_by_root.entry(first_root).or_default().push(pair.first);
        members_by_root.entry(second_root).or_default().push(pair.second);
        let current: f64 = match max_scores.get(&first_root) {
            Some(score) => *score,
            None => pair.score,
        };
        if pair.score > current {
            max_scores.insert(first_root, pair.score);
        } else {
            max_scores.insert(first_root, current);
        }
    }
    // `Vec::new()` collects one group per connected component.
    let mut groups: Vec<ReportGroup> = Vec::new();
    for (root, mut members) in members_by_root {
        members.sort_unstable();
        members.dedup();
        members.sort_by(|left, right| {
            let left_passage: &ReportPassage = &passages[*left];
            let right_passage: &ReportPassage = &passages[*right];
            return left_passage
                .path
                .cmp(&right_passage.path)
                .then_with(|| return left_passage.start_line.cmp(&right_passage.start_line))
                .then_with(|| return left_passage.text.cmp(&right_passage.text));
        });
        let score: f64 = match max_scores.get(&root) {
            Some(value) => *value,
            None => 0.0,
        };
        let folder_distance: usize = group_folder_distance(passages, members.as_slice());
        let id: String = group_identifier(passages, members.as_slice());
        groups.push(ReportGroup {
            id,
            score,
            folder_distance,
            passages: members,
        });
    }
    groups.sort_by(|left, right| {
        let left_rank: f64 = left.score
            + (left.folder_distance as f64) * FOLDER_DISTANCE_BONUS;
        let right_rank: f64 = right.score
            + (right.folder_distance as f64) * FOLDER_DISTANCE_BONUS;
        return right_rank
            .total_cmp(&left_rank)
            .then_with(|| return left.id.cmp(&right.id));
    });
    return groups;
}

/// What:
///     Finds the representative root of one union-find member and compresses its path.
/// Why:
///     Iterative lookup with path halving keeps the stack flat and the next lookup short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findRoot(parent: number[], index: number): number {
///   while (parent[index] !== index) index = parent[index];
///   return index;
/// }
/// ```
fn find_root(
    parent: &mut [usize],
    mut index: usize,
) -> usize {
    while parent[index] != index {
        let grandparent: usize = parent[parent[index]];
        parent[index] = grandparent;
        index = grandparent;
    }
    return index;
}

/// What:
///     Joins the components of two passage indexes in one union-find array.
/// Why:
///     A scored pair means its two passages belong to the same group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unionRoots(parent: number[], first: number, second: number): void {
///   const a = findRoot(parent, first); const b = findRoot(parent, second);
///   if (a !== b) parent[b] = a;
/// }
/// ```
fn union_roots(
    parent: &mut [usize],
    first: usize,
    second: usize,
) {
    let first_root: usize = find_root(parent, first);
    let second_root: usize = find_root(parent, second);
    if first_root != second_root {
        parent[second_root] = first_root;
    }
}

/// What:
///     Builds the stable identifier of one group from its passages' paths and texts.
/// Why:
///     A dismissed group must come back when a path or text changes,
///     and moving a passage to other lines in its file must not bring it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupIdentifier(passages, members): string {
///   const entries = members.map((i) => [passages[i].path, passages[i].text]).sort();
///   const hash = createHash('sha256');
///   for (const [path, text] of entries) hash.update(`${path.length}:${path}${text.length}:${text}`);
///   return hash.digest('hex').slice(0, 12);
/// }
/// ```
fn group_identifier(
    passages: &[ReportPassage],
    members: &[usize],
) -> String {
    // `Vec::new()` collects each member's path and text without its line numbers.
    let mut entries: Vec<(&str, &str)> = Vec::with_capacity(members.len());
    for member in members.iter() {
        let passage: &ReportPassage = &passages[*member];
        entries.push((passage.path.as_str(), passage.text.as_str()));
    }
    entries.sort_unstable();
    // `Sha256::new()` starts a new digest that each entry updates.
    let mut hasher = Sha256::new();
    hasher.update(b"duplicate-prose-group-v1");
    for (path, text) in entries {
        hasher.update(path.len().to_le_bytes());
        hasher.update(path.as_bytes());
        hasher.update(text.len().to_le_bytes());
        hasher.update(text.as_bytes());
    }
    // `finalize` produces the 32-byte digest of every path and text.
    let digest = hasher.finalize();
    // `String::new()` collects the hexadecimal prefix.
    let mut id: String = String::new();
    for byte in digest.iter().take(GROUP_ID_HEX_DIGITS / 2) {
        id.push_str(format!("{byte:02x}").as_str());
    }
    return id;
}

/// What:
///     Measures how far apart the files of one group lie in the folder tree.
/// Why:
///     The largest pairwise folder distance makes a group whose copies sit in unrelated folders prefer higher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupFolderDistance(passages, members): number {
///   let best = 0;
///   for (let i = 0; i < members.length; i++) for (let j = i + 1; j < members.length; j++)
///     best = Math.max(best, folderDistance(passages[members[i]].path, passages[members[j]].path));
///   return best;
/// }
/// ```
fn group_folder_distance(
    passages: &[ReportPassage],
    members: &[usize],
) -> usize {
    // `usize` starts at zero for passages sharing a folder.
    let mut best: usize = 0;
    for left in 0..members.len() {
        let left_path: &str = passages[members[left]].path.as_str();
        for right in (left + 1)..members.len() {
            let right_path: &str = passages[members[right]].path.as_str();
            let distance: usize = folder_distance(left_path, right_path);
            if distance > best {
                best = distance;
            }
        }
    }
    return best;
}

/// What:
///     Counts the folder-tree steps between the folders holding two repository-relative files.
/// Why:
///     Two files in the same folder have distance zero,
///     while two files in unrelated folders have the sum of their folder depths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderDistance(a: string, b: string): number {
///   const pa = a.split('/').slice(0, -1); const pb = b.split('/').slice(0, -1);
///   let common = 0; while (pa[common] === pb[common] && common < pa.length && common < pb.length) common++;
///   return pa.length + pb.length - 2 * common;
/// }
/// ```
fn folder_distance(
    first_path: &str,
    second_path: &str,
) -> usize {
    // `split('/').collect()` gives the path parts including the file name.
    let first_parts: Vec<&str> = first_path.split('/').collect();
    let second_parts: Vec<&str> = second_path.split('/').collect();
    // `len() - 1` drops the file name so only folder parts remain.
    let first_depth: usize = first_parts.len().saturating_sub(1);
    let second_depth: usize = second_parts.len().saturating_sub(1);
    // `usize` counts matching folder parts from the repository root down.
    let mut common: usize = 0;
    while common < first_depth
        && common < second_depth
        && first_parts[common] == second_parts[common]
    {
        common += 1;
    }
    return first_depth + second_depth - 2 * common;
}
