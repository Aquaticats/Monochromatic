//! What:
//! Deletion of claimed folders by several worker threads,
//! and the first action of a later pass:
//! emptying the trash directory of every claim a stopped pass left,
//! also with several workers.
//! Why:
//! The claim into the trash is fast and takes the locks;
//! deleting a claimed tree is the slow part and runs after the locks are released.
//! A killed run leaves whole claimed folders in the trash,
//! and the next run finishes them under the identity recorded in each claim's name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function deleteClaims(claims: ClaimedFolder[]): [number, ClaimDeletion][]
//! export function emptyTrashInParallel(trash: string, deadline: Deadline): TrashSweep
//! ```

/// The claims and their deletion results.
use super::removal_guard::ClaimedFolder;
/// The identity a trash entry's name records.
use crate::lean_removal::judged_identity_of_trash_name;
/// The identity type the worker compares.
use crate::lean_removal::ClaimIdentity;
/// The deletion that checks the identity and counts disk blocks.
use crate::lean_removal::{
    Refusal,
    allocated_bytes_of,
    delete_claimed,
};
/// What a deletion did.
use crate::lean_removal::Deleted;
/// The sweep report type.
use crate::lean_removal::TrashSweep;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The file system listing and path types.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
    sync::{
        Mutex,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
};

/// What:
/// The upper bound on deletion workers.
/// Why:
/// The brief asks for several workers.
/// The measured 10,000-folder run used eight workers and finished its judgment and set-aside under a minute.
const WORKER_LIMIT: usize = 8;

/// What:
/// `fn worker_count(items: usize) -> usize` is how many deletion workers this batch gets.
/// Why:
/// A worker count of one for one entry avoids a thread for nothing,
/// and several workers are used when there are at least two entries and the machine allows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const workerCount = (items: number): number => Math.min(items, Math.max(2, Math.min(8, availableParallelism())))
/// ```
fn worker_count(items: usize) -> usize {
    if items <= 1 {
        return items.max(1);
    }
    let available: usize = std::thread::available_parallelism().map_or(2, |count| {
        return count.get();
    });
    return available.clamp(2, WORKER_LIMIT).min(items);
}

/// What:
/// `fn in_parallel<T, F>(count: usize, work: F) -> Vec<(usize, T)>` runs `work` for every index on several threads,
/// and answers each `(index, result)` in index order.
/// Why:
/// One worker pool serves both deleting this pass's claims and finishing an earlier pass's claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inParallel<T>(count: number, work: (index: number) => T): [number, T][] { const next = new AtomicUsize(0); const results = []; await Promise.all(Array.from({ length: workerCount(count) }, async () => { for (;;) { const i = next.fetchAdd(1); if (i >= count) break; results.push([i, work(i)]); } })); return results.sort((a, b) => a[0] - b[0]); }
/// ```
fn in_parallel<T, F>(
    count: usize,
    work: F,
) -> Vec<(usize, T)>
where
    T: Send,
    F: Fn(usize) -> T + Sync,
{
    if count == 0 {
        return Vec::new();
    }
    let next: AtomicUsize = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, T)>> = Mutex::new(Vec::with_capacity(count));
    let workers: usize = worker_count(count);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            let work_ref = &work;
            let next_ref = &next;
            let results_ref = &results;
            scope.spawn(move || loop {
                let index: usize = next_ref.fetch_add(1, Ordering::Relaxed);
                if index >= count {
                    break;
                }
                let produced: T = work_ref(index);
                results_ref
                    .lock()
                    .expect("deletion result lock is not poisoned")
                    .push((index, produced));
            });
        }
    });
    let mut ordered: Vec<(usize, T)> = results
        .into_inner()
        .expect("deletion result lock is not poisoned");
    ordered.sort_by_key(|(index, _)| return *index);
    return ordered;
}

/// What the deletion of one claimed folder did.
#[derive(Debug)]
pub enum ClaimDeletion {
    /// The whole claim was deleted.
    Removed(
        /// What was deleted.
        Deleted,
    ),
    /// Part of the claim stayed.
    PartlyRemoved(
        /// What was deleted and what stayed.
        Deleted,
    ),
    /// Another owner had already removed the claimed entry.
    Gone,
    /// A refusal not covered above.
    Refused(
        /// The refusal text.
        String,
    ),
}

/// What:
/// `pub fn delete_claims(claims: &[ClaimedFolder]) -> Vec<(usize, ClaimDeletion)>` deletes claimed folders with several workers.
/// Why:
/// The work is independent per claim and the identity check is inside each deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const deleteClaims = (claims: ClaimedFolder[]) => inParallel(claims.length, (i) => { try { return { removed: deleteClaimed(claims[i].claimed, claims[i].identity, allocatedBytesOf) }; } catch (e) { ... } })
/// ```
pub fn delete_claims(claims: &[ClaimedFolder]) -> Vec<(usize, ClaimDeletion)> {
    return in_parallel(claims.len(), |index| {
        return delete_one(&claims[index]);
    });
}

/// What:
/// `fn delete_one(claim: &ClaimedFolder) -> ClaimDeletion` deletes one claim after its identity check.
/// Why:
/// Every deletion goes through the one primitive that rechecks the identity and never follows a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deleteOne = (claim: ClaimedFolder): ClaimDeletion => { try { return { removed: deleteClaimed(claim.claimed, claim.identity, allocatedBytesOf) }; } catch (e) { if (e.kind === 'gone') return { gone: true }; if (e.kind === 'partly-removed') return { partlyRemoved: e.deleted }; return { refused: String(e) }; } }
/// ```
fn delete_one(claim: &ClaimedFolder) -> ClaimDeletion {
    return match delete_claimed(&claim.claimed, claim.identity, allocated_bytes_of) {
        Ok(deleted) => ClaimDeletion::Removed(deleted),
        Err(Refusal::Gone(_)) => ClaimDeletion::Gone,
        Err(Refusal::PartlyRemoved {
            deleted,
            ..
        }) => ClaimDeletion::PartlyRemoved(deleted),
        Err(refusal) => ClaimDeletion::Refused(refusal.to_string()),
    };
}

/// What a trash entry's deletion worker produces.
enum TrashJobResult {
    /// The claim was deleted.
    Removed(Deleted),
    /// Part of the claim stayed.
    PartlyRemoved(Deleted),
    /// It was gone already.
    Gone,
    /// It could not be deleted.
    Refused(String),
    /// The deadline passed before this job started.
    Cut,
}

/// What:
/// `pub fn empty_trash_in_parallel(trash: &Path, deadline: &Deadline) -> TrashSweep` finishes an earlier run's claims with several workers.
/// Why:
/// A stopped pass leaves whole folders in the trash,
/// and the next pass deletes them first under the identity each name records.
/// An entry whose name records no judgement is left and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function emptyTrashInParallel(trash: string, deadline: Deadline): TrashSweep { const entries = readdirSorted(trash); ... inParallel(jobs.length, (i) => deadline.passed() ? { cut: true } : deleteCheck(entry)); ... }
/// ```
pub fn empty_trash_in_parallel(
    trash: &Path,
    deadline: &Deadline,
) -> TrashSweep {
    let mut sweep: TrashSweep = TrashSweep::default();
    let Ok(entries) = fs::read_dir(trash) else {
        return sweep;
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        paths.push(entry.path());
    }
    paths.sort();
    let mut jobs: Vec<(usize, PathBuf, ClaimIdentity)> = Vec::new();
    for (order, path) in paths.iter().enumerate() {
        match judged_identity_of_trash_name(path) {
            Some(identity) => jobs.push((order, path.clone(), identity)),
            None => sweep.left.push(path.display().to_string()),
        }
    }
    let results: Vec<(usize, TrashJobResult)> = in_parallel(jobs.len(), |index| {
        if deadline.passed() {
            return TrashJobResult::Cut;
        }
        return match delete_claimed(&jobs[index].1, jobs[index].2, allocated_bytes_of) {
            Ok(deleted) => TrashJobResult::Removed(deleted),
            Err(Refusal::Gone(_)) => TrashJobResult::Gone,
            Err(Refusal::PartlyRemoved {
                deleted,
                ..
            }) => TrashJobResult::PartlyRemoved(deleted),
            Err(refusal) => TrashJobResult::Refused(refusal.to_string()),
        };
    });
    for (index, result) in results {
        let path: &Path = &jobs[index].1;
        match result {
            TrashJobResult::Removed(deleted) => {
                sweep.deleted.push(path.display().to_string());
                sweep.bytes += deleted.bytes;
                sweep.modes_added.extend(deleted.modes_added);
            }
            TrashJobResult::PartlyRemoved(deleted) => {
                let reason: String = Refusal::PartlyRemoved {
                    path: path.to_path_buf(),
                    deleted: deleted.clone(),
                }
                .to_string();
                sweep.bytes += deleted.bytes;
                sweep.modes_added.extend(deleted.modes_added);
                sweep.failures.push(reason);
            }
            TrashJobResult::Gone => {}
            TrashJobResult::Refused(reason) => sweep.failures.push(reason),
            TrashJobResult::Cut => sweep.cut = true,
        }
    }
    return sweep;
}
