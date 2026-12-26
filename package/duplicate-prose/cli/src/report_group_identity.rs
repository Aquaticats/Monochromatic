//! What:
//!     Builds a group's stable identifier and measures how far apart its files lie.
//! Why:
//!     A dismissed group must return when a path or text changes,
//!     moving a passage within its file must not bring it back,
//!     and far-apart copies rank higher when scores are nearly equal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reportGroupIdentity.ts
//! // groupIdentifier(passages, members): string
//! // groupFolderDistance(passages, members): number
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

/// Import the group identifier width.
/// What:
///     `GROUP_ID_HEX_DIGITS` is how many hexadecimal digits the identifier keeps;
///     its siblings are the report threshold and text length.
/// Why:
///     Identifiers read this named setting rather than a repeated literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GROUP_ID_HEX_DIGITS } from './reportSettings.ts';
/// ```
use crate::report_settings::GROUP_ID_HEX_DIGITS;
/// Import the shared passage record.
/// What:
///     `ReportPassage` holds one current passage's path,
///     line,
///     text and hash;
///     its sibling `ReportGroup` holds the grouped passage indexes.
/// Why:
///     The identifier hashes paths and texts while the distance reads only paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReportPassage } from './reportModel.ts';
/// ```
use crate::report_model::ReportPassage;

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
pub(crate) fn group_identifier(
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
pub(crate) fn group_folder_distance(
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
