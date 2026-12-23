//! What:
//!  Ages abandoned commit scratch trees and waits for their collection.
//! Why:
//!  A scenario that killed its only writer dates the leftover trees past the
//!  production grace so the real service sweep collects them,
//!  and then checks that no scratch tree remains.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { ageAbandonedScratchTrees, waitForScratchTreesCollected } from './leftover-fixture.ts';
//! ```

/// Import the shared client scratch name prefixes.
/// What:
///     `CLIENT_SCRATCH_PREFIX` and `EARLIER_CLIENT_SCRATCH_PREFIX` identify current and earlier commit scratch trees.
/// Why:
///     Ageing and collection filter the same tree names the classifier reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIENT_SCRATCH_PREFIX = 'monochromatic-git-policy-cli-service-';
/// const EARLIER_CLIENT_SCRATCH_PREFIX = 'cli-git-service-';
/// ```
use crate::concurrent_leftovers::{
    CLIENT_SCRATCH_PREFIX,
    EARLIER_CLIENT_SCRATCH_PREFIX,
};
/// Import filesystem and time types for metadata reads and timestamp updates.
/// What:
///     `fs` reads directory entries and file metadata,
///     `FileTimes` sets access and modification times,
///     and `SystemTime` carries the injected or current wall clock.
/// Why:
///     The helper changes only the modification and access times of abandoned scratch trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat, readdir, utimes } from 'node:fs/promises';
/// ```
use std::fs::{
    self,
    FileTimes,
};
/// Import duration and system time values.
/// What:
///     `Duration` measures the abandoned age and the collection timeout,
///     and `SystemTime` is the clock value aged trees are dated from.
/// Why:
///     The deadline and the timestamp both need bounded time arithmetic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and numerical millisecond totals
/// ```
use std::time::{
    Duration,
    SystemTime,
};
/// Import borrowed and owned paths.
/// What:
///     `Path` accepts a borrowed common Git directory and `PathBuf` owns each scratch root.
/// Why:
///     Callers keep ownership of their repository paths while the helper joins children.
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
///  Minutes in one hour.
/// Why:
///  The abandoned age is declared in hours and converted through minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINUTES_PER_HOUR = 60;
/// ```
const MINUTES_PER_HOUR: u64 = 60;

/// What:
///  Seconds in one minute.
/// Why:
///  The abandoned age converts minutes to seconds before milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECONDS_PER_MINUTE = 60;
/// ```
const SECONDS_PER_MINUTE: u64 = 60;

/// What:
///  Milliseconds in one second.
/// Why:
///  Filesystem timestamps and the captured constant use milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_SECOND = 1_000;
/// ```
const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// What:
///  The abandonment age in hours.
/// Why:
///  A scratch tree with no writer for this long may be collected by a sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_TREE_ABANDONED_AFTER_HOURS = 2;
/// ```
const SCRATCH_TREE_ABANDONED_AFTER_HOURS: u64 = 2;

/// What:
///  How long a commit scratch tree stays before the repository sweep may remove it,
///  in milliseconds.
/// Why:
///  The scenario dates abandoned trees past the production grace,
///  and this value mirrors the wrapper's `SCRATCH_TREE_ABANDONED_AFTER` declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SCRATCH_TREE_ABANDONED_AFTER_MS = 2 * 60 * 60 * 1_000;
/// ```
pub const SCRATCH_TREE_ABANDONED_AFTER_MS: u64 = SCRATCH_TREE_ABANDONED_AFTER_HOURS
    * MINUTES_PER_HOUR
    * SECONDS_PER_MINUTE
    * MILLISECONDS_PER_SECOND;

/// What:
///  Margin past the abandonment age so a sweep's strict comparison sees the tree as abandoned.
/// Why:
///  The age is dated a minute older than the threshold to cross the boundary safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ABANDONED_AGE_MARGIN_MS = 1_000 * 60;
/// ```
const ABANDONED_AGE_MARGIN_MS: u64 = MILLISECONDS_PER_SECOND * MINUTES_PER_HOUR;

/// What:
///  Pause between looks for the collection of abandoned scratch trees,
///  in milliseconds.
/// Why:
///  The wait polls at the same interval as the TypeScript helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_COLLECTION_POLL_MS = 25;
/// ```
const SCRATCH_COLLECTION_POLL_MS: u64 = 25;

/// What:
///  How long a scenario waits for the service to sweep an aged scratch tree,
///  in milliseconds.
/// Why:
///  The wait is bounded so a surviving tree is reported rather than waited for forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_COLLECTION_DEADLINE_MS = 5_000;
/// ```
const SCRATCH_COLLECTION_DEADLINE_MS: u64 = 5_000;

/// What:
///  Whether one entry name in a repository scratch directory is a commit scratch tree.
/// Why:
///  Only current and earlier client scratch tree names are aged or reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.startsWith(CLIENT_SCRATCH_PREFIX) || name.startsWith(EARLIER_CLIENT_SCRATCH_PREFIX)
/// ```
fn is_commit_scratch_tree(name: &str) -> bool {
    // What: Match either prefix name rule.
    // Why: Both release spellings can leave trees until a sweep collects them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return name.startsWith(CLIENT_SCRATCH_PREFIX) || name.startsWith(EARLIER_CLIENT_SCRATCH_PREFIX);
    // ```
    return name.starts_with(CLIENT_SCRATCH_PREFIX)
        || name.starts_with(EARLIER_CLIENT_SCRATCH_PREFIX);
}

/// What:
///  The current and earlier repository scratch directories of one common Git directory.
/// Why:
///  Both directories are aged and checked for remaining trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [join(commonDir, 'monochromatic-git-policy-cli-scratch'), join(commonDir, 'cli-git-scratch')]
/// ```
fn scratch_roots_in(common_dir: &Path) -> [PathBuf; 2] {
    // What: Join both fixed folder names under the common directory.
    // Why: The folder order matches the TypeScript helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [join(commonDir, 'monochromatic-git-policy-cli-scratch'), join(commonDir, 'cli-git-scratch')];
    // ```
    return [
        common_dir.join("monochromatic-git-policy-cli-scratch"),
        common_dir.join("cli-git-scratch"),
    ];
}

/// What:
///  Entry names in one scratch directory,
///  none when the directory does not exist.
/// Why:
///  A repository that never wrote a scratch tree has no folders to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await readdir(root); } catch (error) { if (error.code === 'ENOENT') return []; throw error; }
/// ```
fn names_in_scratch_root(root: &Path) -> Result<Vec<String>, String> {
    // What: Read the directory contents.
    // Why: A missing directory is normal while any other failure is a boundary error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = await readdir(root);
    // ```
    let reading = match fs::read_dir(root) {
        Ok(reading) => reading,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // What: Return an empty name list when the directory is absent.
            // Why: A repository without scratch state has nothing to age or report.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return Ok(Vec::new());
        }
        Err(error) => {
            // What: Return the read failure for a non-missing directory.
            // Why: Unreadable or non-directory roots are rejected like the reference throws.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error.to_string());
        }
    };
    // What: Collect each entry name as owned text.
    // Why: Aging and filtering work on names before joining the root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await readdir(root);
    // ```
    let mut names: Vec<String> = Vec::new();
    for listed in reading {
        // What: Read one entry or return its boundary error.
        // Why: A failed listing must not silently hide a scratch tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = await entry();
        // ```
        let entry = listed.map_err(|error| {
            return error.to_string();
        })?;
        // What: Convert the entry file name to text with replacement for invalid bytes.
        // Why: Node's directory listing returns string names with the same replacement behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // names.push(entry.name);
        // ```
        let name: String = entry.file_name().to_string_lossy().into_owned();
        names.push(name);
    }
    // What: Return the collected entry names.
    // Why: Callers filter them for commit scratch trees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return Ok(names);
}

/// What:
///  Ages abandoned commit scratch trees in both scratch directories.
/// Why:
///  A killed commit's tree must be dated past the production grace before a sweep collects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ageAbandonedScratchTrees(repository);
/// ```
pub async fn age_abandoned_scratch_trees(common_dir: &Path) -> Result<(), String> {
    // What: Age trees relative to the current clock.
    // Why: Production callers do not supply a clock reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aged = new Date(Date.now() - SCRATCH_TREE_ABANDONED_AFTER_MS - ABANDONED_AGE_MARGIN_MS);
    // ```
    return age_abandoned_scratch_trees_at(common_dir, SystemTime::now()).await;
}

/// What:
///  Ages abandoned commit scratch trees relative to one supplied clock reading.
/// Why:
///  Deterministic tests inject the TypeScript capture's fixed `Date.now` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ageAbandonedScratchTreesWith(commonDir, now);
/// ```
pub async fn age_abandoned_scratch_trees_at(
    common_dir: &Path,
    now: SystemTime,
) -> Result<(), String> {
    // What: Subtract the abandonment age and its margin from the clock reading.
    // Why: The timestamp must cross the sweep's strict comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aged = new Date(now - SCRATCH_TREE_ABANDONED_AFTER_MS - ABANDONED_AGE_MARGIN_MS);
    // ```
    let age: Duration =
        Duration::from_millis(SCRATCH_TREE_ABANDONED_AFTER_MS + ABANDONED_AGE_MARGIN_MS);
    let aged: SystemTime = now
        .checked_sub(age)
        .ok_or_else(|| {
            return "the supplied clock reading is earlier than the abandonment age".to_owned();
        })?;
    // What: Visit both scratch directories in the reference order.
    // Why: A tree can stand in either the current or the earlier folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const root of scratchRootsIn(commonDir)) { ... }
    // ```
    for root in scratch_roots_in(common_dir) {
        // What: Read the entry names of this root.
        // Why: Only entries matching a commit scratch tree prefix are dated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names = await namesInScratchRoot(root);
        // ```
        let names: Vec<String> = names_in_scratch_root(&root)?;
        for name in names {
            if !is_commit_scratch_tree(name.as_str()) {
                continue;
            }
            // What: Join the scratch directory and tree name.
            // Why: Metadata and timestamp calls need the entry's own path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const path = join(root, name);
            // ```
            let path: PathBuf = root.join(name.as_str());
            // What: Read the entry's own metadata without following a link.
            // Why: Only a real directory is aged; files and links keep their times.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const info = await lstat(path);
            // ```
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => return Err(error.to_string()),
            };
            if !metadata.is_dir() {
                continue;
            }
            // What: Open the directory only to update its access and modification times.
            // Why: `set_times` needs a descriptor and does not change directory contents.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await utimes(path, aged, aged);
            // ```
            let directory = fs::File::open(path.as_path()).map_err(|error| {
                return error.to_string();
            })?;
            let times: FileTimes = FileTimes::new().set_accessed(aged).set_modified(aged);
            directory.set_times(times).map_err(|error| {
                return error.to_string();
            })?;
        }
    }
    // What: Return success after visiting both roots.
    // Why: The caller may now wait for the sweep to collect the aged trees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  Lists the commit scratch trees still in both repository scratch directories.
/// Why:
///  The collection wait reports any tree that survived its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = await Promise.all(scratchRootsIn(commonDir).map(namesInScratchRoot));
/// return found.flat().filter(isCommitScratchTree);
/// ```
pub(crate) fn scratch_trees_in(common_dir: &Path) -> Result<Vec<String>, String> {
    // What: Collect entry names from both roots in reference order.
    // Why: The returned surviving names follow the same root order as TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = [];
    // ```
    let mut trees: Vec<String> = Vec::new();
    for root in scratch_roots_in(common_dir) {
        // What: Read one root's names.
        // Why: Missing roots contribute no names and non-missing failures surface.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names = await namesInScratchRoot(root);
        // ```
        let names: Vec<String> = names_in_scratch_root(&root)?;
        for name in names {
            if is_commit_scratch_tree(name.as_str()) {
                trees.push(name);
            }
        }
    }
    // What: Return the surviving scratch tree names.
    // Why: An empty list means the sweep collected them all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trees;
    // ```
    return Ok(trees);
}

/// What:
///  Waits until both scratch directories hold no commit scratch tree.
/// Why:
///  A scenario checks the real service sweep with the recorded poll and deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForScratchTreesCollected(repository);
/// ```
pub async fn wait_for_scratch_trees_collected(
    common_dir: &Path,
) -> Result<Vec<String>, String> {
    // What: Wait with the production poll interval and deadline.
    // Why: Production callers use the exact TypeScript bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + SCRATCH_COLLECTION_DEADLINE_MS;
    // ```
    return wait_for_scratch_trees_collected_with(
        common_dir,
        Duration::from_millis(SCRATCH_COLLECTION_DEADLINE_MS),
        Duration::from_millis(SCRATCH_COLLECTION_POLL_MS),
    )
    .await;
}

/// What:
///  Waits for scratch tree collection with explicit timeout and poll bounds.
/// Why:
///  Tests exercise the deadline path without waiting five seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// waitForScratchTreesCollectedWith(commonDir, timeout, poll);
/// ```
pub async fn wait_for_scratch_trees_collected_with(
    common_dir: &Path,
    timeout: Duration,
    poll: Duration,
) -> Result<Vec<String>, String> {
    // What: Start the deadline before the first poll pause.
    // Why: The TypeScript loop awaits one interval before its first listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Instant.now() + timeout;
    // ```
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        // What: Pause for one poll interval.
        // Why: The TypeScript loop yields from the interval iterator before listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for await (const _tick of ticks(poll)) { ... }
        // ```
        tokio::time::sleep(poll).await;
        // What: Read the trees currently present.
        // Why: Emptiness ends the wait immediately and other errors surface.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trees = await scratchTreesIn(commonDir);
        // ```
        let trees: Vec<String> = scratch_trees_in(common_dir)?;
        if trees.is_empty() || tokio::time::Instant::now() >= deadline {
            // What: Return the remaining trees, empty when collected.
            // Why: The caller reports every surviving tree at the deadline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return trees;
            // ```
            return Ok(trees);
        }
    }
}

/// What:
///  Unit and fixture controls for scratch ageing and collection waits.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_leftovers_scratch_age_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_leftovers_scratch_age_tests.rs"]
mod tests;

/// What:
///  Unit controls that scan the production abandonment-age declaration.
/// Why:
///  The scan guard has its own sidecar and planted source samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_leftovers_production_age_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_leftovers_production_age_tests.rs"]
mod production_age_tests;
