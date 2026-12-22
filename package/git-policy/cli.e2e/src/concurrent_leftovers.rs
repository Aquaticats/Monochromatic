//! What:
//!  Classifies Git administrative entries that must not survive a finished run:
//!  lock files and lock directories,
//!  client scratch directories,
//!  transaction directories and the legacy transaction directory,
//!  shadow repositories under either data-folder spelling,
//!  and transient capture-store entries.
//! Why:
//!  The concurrent run observation reports exact leftover identities,
//!  so each classified root must match the TypeScript reference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { classifyLeftovers } from './leftover-fixture.ts';
//! ```

/// Import the shared JavaScript UTF-16 ordering.
/// What:
///     `js_order` orders two strings by UTF-16 code units.
/// Why:
///     The TypeScript classifier sorts distinct roots with `localeCompare`,
///     and the captured lowercase ASCII paths have the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left.localeCompare(right)
/// ```
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::js_order;
/// Import the filesystem reader for walking a real common Git directory.
/// What:
///     `std::fs` reads directories and entry metadata without spawning a process.
/// Why:
///     The observation helper must return identities found in a disposable tree,
///     not only classify a list supplied by a caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir } from 'node:fs/promises';
/// ```
use std::fs;
/// Import borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem location and `PathBuf` owns one.
/// Why:
///     Public boundaries accept borrowed paths while recursive walking owns child paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Capture-store entries that persist between transactions.
/// Why:
///  The worktree identity,
///  sequence and landed-record directory are not transient leftover state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERSISTENT_CAPTURE_ENTRIES = new Set(['worktree-id', 'sequence', 'landed']);
/// ```
const PERSISTENT_CAPTURE_ENTRIES: &[&str] = &["worktree-id", "sequence", "landed"];

/// What:
///  The name prefix of the current commit client scratch directory.
/// Why:
///  A killed client can leave this directory in any listed folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIENT_SCRATCH_PREFIX = 'monochromatic-git-policy-cli-service-';
/// ```
pub(crate) const CLIENT_SCRATCH_PREFIX: &str = "monochromatic-git-policy-cli-service-";

/// What:
///  The name prefix of a client scratch directory from before the rename.
/// Why:
///  A program before the rename can still leave its scratch directory behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EARLIER_CLIENT_SCRATCH_PREFIX = 'cli-git-service-';
/// ```
pub(crate) const EARLIER_CLIENT_SCRATCH_PREFIX: &str = "cli-git-service-";

/// What:
///  Returns the leftover root an entry belongs to,
///  or nothing when the entry is not leftover state.
/// Why:
///  Every nested file and directory under one leftover root must collapse to that root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// leftoverRoot('cli-git-transactions/0a1b/owner.json') // => 'cli-git-transactions/0a1b'
/// ```
fn leftover_root(entry: &str) -> Option<String> {
    // What: Split the relative entry into `/` segments.
    // Why: The root rule examines each segment and its one or two parents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = entry.split('/');
    // ```
    let segments: Vec<&str> = entry.split('/').collect();
    // What: Read the first segment.
    // Why: Everything under `objects` is ignored as Git object storage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (segments[0] === 'objects') return [];
    // ```
    if segments.first().copied() == Some("objects") {
        // What: Return no leftover root for an object-storage entry.
        // Why: Pack and temporary lock files under `objects` are not administrative leftovers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return None;
    }
    // What: Walk each segment with its position.
    // Why: Transaction, shadow and capture-root rules depend on parent segments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // segments.findIndex((segment, index) => ...)
    // ```
    for (index, segment) in segments.iter().enumerate() {
        // What: Read the segment immediately before this one.
        // Why: A transaction entry is rooted below `cli-git-transactions`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const previous = segments[index - 1];
        // ```
        let previous: Option<&str> = if index == 0 {
            None
        } else {
            Some(segments[index - 1])
        };
        // What: Read the segment two positions before this one.
        // Why: Shadow and landed-capture roots depend on their grandparent folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const grandparent = segments[index - 2];
        // ```
        let grandparent: Option<&str> = if index < 2 {
            None
        } else {
            Some(segments[index - 2])
        };
        // What: Mark a transient entry under the capture store.
        // Why: The identity, sequence and landed directory persist and are not leftovers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // segments[index - 1] === 'cli-git-captures' && !PERSISTENT_CAPTURE_ENTRIES.has(segment)
        // ```
        let capture_entry: bool = previous == Some("cli-git-captures")
            && !PERSISTENT_CAPTURE_ENTRIES.contains(segment);
        // What: Mark a record under the landed capture directory.
        // Why: Each landed record is pruned by the last finishing transaction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // segments[index - 1] === 'landed' && segments[index - 2] === 'cli-git-captures'
        // ```
        let landed_entry: bool = previous == Some("landed")
            && grandparent == Some("cli-git-captures");
        // What: Mark a shadow-repository child under either data-folder spelling.
        // Why: A shadow repository left behind is leftover state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // segments[index - 1] === 'shadow' && ['monochromatic-git-policy-cli', 'cli-git'].includes(segments[index - 2])
        // ```
        let shadow_entry: bool = previous == Some("shadow")
            && (grandparent == Some("monochromatic-git-policy-cli")
                || grandparent == Some("cli-git"));
        // What: Mark a child of the transaction directory.
        // Why: A transaction directory and its staging siblings are leftovers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // segments[index - 1] === 'cli-git-transactions'
        // ```
        let transaction_entry: bool = previous == Some("cli-git-transactions");
        // What: Combine every root rule for this segment.
        // Why: The first matching segment names the distinct root to report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const roots = segment.endsWith('.lock') || ...;
        // ```
        let roots: bool = segment.ends_with(".lock")
            || segment.starts_with(CLIENT_SCRATCH_PREFIX)
            || segment.starts_with(EARLIER_CLIENT_SCRATCH_PREFIX)
            || *segment == "cli-git-transaction"
            || transaction_entry
            || shadow_entry
            || capture_entry
            || landed_entry;
        if roots {
            // What: Join the segments through the matching root into one owned path.
            // Why: Callers report this relative identity and never its nested children.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return segments.slice(0, index + 1).join('/');
            // ```
            return Some(segments[..=index].join("/"));
        }
    }
    // What: Return no root when no segment matched.
    // Why: Ordinary Git and wrapper records are not leftovers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [];
    // ```
    return None;
}

/// What:
///  Reduces a recursive listing of the Git common directory to sorted distinct leftover roots.
/// Why:
///  The run observation reports specific leftover identities rather than a boolean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// classifyLeftovers(['index.lock', 'cli-git-transactions', 'objects/pack/x.lock']) // => ['index.lock']
/// ```
pub fn classify_leftovers(entries: &[String]) -> Vec<String> {
    // What: Collect distinct roots in insertion order.
    // Why: Duplicate nested entries must not report one root more than once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = new Set();
    // ```
    let mut roots: Vec<String> = Vec::new();
    for entry in entries {
        // What: Ask which root this entry belongs to.
        // Why: Entries outside every leftover root are ignored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = leftoverRoot(entry);
        // ```
        if let Some(root) = leftover_root(entry) {
            // What: Keep the root only on its first appearance.
            // Why: The set semantics of the reference collapse repeated roots.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!roots.has(root)) roots.add(root);
            // ```
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
    }
    // What: Sort the roots with the shared JavaScript order.
    // Why: The observation's leftover identities must be deterministic like TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // [...roots].toSorted((left, right) => left.localeCompare(right))
    // ```
    roots.sort_by(|left, right| {
        return js_order(left.as_str(), right.as_str());
    });
    // What: Return the sorted distinct roots.
    // Why: Every observation comparison reads this list in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...roots];
    // ```
    return roots;
}

/// What:
///  Lists the `.git/`-prefixed leftover identities found under one common Git directory.
/// Why:
///  `observeRun` reports leftover identities such as `.git/index.lock` in its observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// classifyLeftovers(await readdir(commonDir, { recursive: true })).map((entry) => `.git/${entry}`)
/// ```
pub async fn leftover_identities_in_common_dir(
    common_dir: &Path,
) -> Result<Vec<String>, String> {
    // What: Recursively list every entry relative to the common directory.
    // Why: Leftover roots can stand several folders below the common directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = await readdir(commonDir, { recursive: true });
    // ```
    let mut entries: Vec<String> = Vec::new();
    collect_relative_entries(common_dir, "", &mut entries)?;
    // What: Classify the listing into distinct roots.
    // Why: Only the root identity of each leftover is reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = classifyLeftovers(entries);
    // ```
    let roots: Vec<String> = classify_leftovers(&entries);
    // What: Prefix each root with `.git/` in the observation's spelling.
    // Why: The invariant checker compares the full `.git/...` identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return roots.map((entry) => `.git/${entry}`);
    // ```
    let mut identities: Vec<String> = Vec::new();
    for root in roots {
        identities.push(format!(".git/{root}"));
    }
    // What: Return the ordered identities.
    // Why: The observation appends them to its leftover list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return identities;
    // ```
    return Ok(identities);
}

/// What:
///  Appends every entry below one directory as a `/`-separated relative path.
/// Why:
///  The classifier reads the same shape that Node's recursive `readdir` returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of await readdir(directory, { withFileTypes: true })) {
///   entries.push(prefix ? `${prefix}/${entry.name}` : entry.name);
///   if (entry.isDirectory()) await collect(join(directory, entry.name), relative);
/// }
/// ```
fn collect_relative_entries(
    directory: &Path,
    prefix: &str,
    entries: &mut Vec<String>,
) -> Result<(), String> {
    // What: Read one directory listing.
    // Why: A missing or unreadable common directory is a boundary error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const children = await readdir(directory);
    // ```
    let reading = fs::read_dir(directory).map_err(|error| {
        return error.to_string();
    })?;
    // What: Collect and sort child paths.
    // Why: Recursive output order must not depend on directory iteration order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const children = (await readdir(directory)).sort();
    // ```
    let mut children: Vec<PathBuf> = Vec::new();
    for child in reading {
        // What: Turn each directory entry result into its path or boundary error.
        // Why: A read failure must not silently omit an entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // entries.push(entry.path());
        // ```
        let child_entry = child.map_err(|error| {
            return error.to_string();
        })?;
        children.push(child_entry.path());
    }
    children.sort_by(|left, right| {
        return js_order(
            left.to_string_lossy().as_ref(),
            right.to_string_lossy().as_ref(),
        );
    });
    for child_path in children {
        // What: Read the entry's own name as text with replacement for invalid bytes.
        // Why: Node's recursive listing returns string names with the same replacement behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.name;
        // ```
        let name: String = child_path
            .file_name()
            .map(|name| {
                return name.to_string_lossy().into_owned();
            })
            .unwrap_or_default();
        // What: Form the `/`-separated path relative to the common directory.
        // Why: The reference listing uses forward slashes at every depth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = prefix ? `${prefix}/${name}` : name;
        // ```
        let relative: String = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        entries.push(relative.clone());
        // What: Inspect the entry without following a symbolic link.
        // Why: A linked folder must not be descended into or loop the walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const info = await lstat(childPath);
        // ```
        let metadata = fs::symlink_metadata(&child_path).map_err(|error| {
            return error.to_string();
        })?;
        if metadata.is_dir() {
            // What: Recurse into a real child directory.
            // Why: Nested transaction, shadow and capture entries need their full paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await collect(join(directory, name), relative);
            // ```
            collect_relative_entries(&child_path, relative.as_str(), entries)?;
        }
    }
    // What: Return after all children were visited.
    // Why: There is no leftover state at this directory itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  Unit and fixture controls for leftover classification.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_leftovers_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_leftovers_tests.rs"]
mod tests;
